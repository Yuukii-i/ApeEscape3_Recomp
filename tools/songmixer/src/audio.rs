//! The sound output. The callback owns the synth; the window talks to it only through
//! `Shared` (atomics) and a lock-free queue. Old songs come back through a second queue so
//! they are freed on the window thread.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use rtrb::{Consumer, Producer, RingBuffer};
use songmixer::arrange::Arrangement;
use songmixer::song::Song;
use songmixer::synth::{Engine, Shared};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;

const MAX_BLOCK: usize = 1024;

pub struct Audio {
    stream: Option<Stream>,
    to_audio: Option<Producer<Arc<Song>>>,
    from_audio: Option<Consumer<Arc<Song>>>,
    to_arr: Option<Producer<Arc<Arrangement>>>,
    from_arr: Option<Consumer<Arc<Arrangement>>>,
    pub rate: u32,
}

impl Audio {
    pub fn new() -> Audio {
        Audio { stream: None, to_audio: None, from_audio: None, to_arr: None, from_arr: None, rate: 0 }
    }

    pub fn ok(&self) -> bool {
        self.stream.is_some()
    }

    pub fn reset(&mut self) {
        self.stream = None;
        self.to_audio = None;
        self.from_audio = None;
        self.to_arr = None;
        self.from_arr = None;
    }

    pub fn drain_returned(&mut self) {
        if let Some(c) = &mut self.from_audio {
            while c.pop().is_ok() {}
        }
        if let Some(c) = &mut self.from_arr {
            while c.pop().is_ok() {}
        }
    }

    pub fn send_song(&mut self, song: Arc<Song>) {
        if let Some(p) = &mut self.to_audio {
            let _ = p.push(song);
        }
    }

    pub fn send_arrangement(&mut self, arr: Arc<Arrangement>) {
        if let Some(p) = &mut self.to_arr {
            let _ = p.push(arr);
        }
    }

    /// Opens the default output device if there is no working stream yet.
    pub fn ensure(&mut self, shared: &Arc<Shared>) {
        if self.stream.is_some() {
            return;
        }
        let host = cpal::default_host();
        let Some(device) = host.default_output_device() else { return };
        let Ok(cfg) = device.default_output_config() else { return };
        let (to_tx, to_rx) = RingBuffer::<Arc<Song>>::new(8);
        let (back_tx, back_rx) = RingBuffer::<Arc<Song>>::new(8);
        let (arr_tx, arr_rx) = RingBuffer::<Arc<Arrangement>>::new(16);
        let (arr_back_tx, arr_back_rx) = RingBuffer::<Arc<Arrangement>>::new(16);
        let fmt = cfg.sample_format();
        let config: StreamConfig = cfg.into();
        let res = match fmt {
            SampleFormat::F32 => build::<f32>(&device, config.clone(), shared.clone(), to_rx, back_tx, arr_rx, arr_back_tx),
            SampleFormat::I16 => build::<i16>(&device, config.clone(), shared.clone(), to_rx, back_tx, arr_rx, arr_back_tx),
            SampleFormat::U16 => build::<u16>(&device, config.clone(), shared.clone(), to_rx, back_tx, arr_rx, arr_back_tx),
            SampleFormat::I32 => build::<i32>(&device, config.clone(), shared.clone(), to_rx, back_tx, arr_rx, arr_back_tx),
            SampleFormat::F64 => build::<f64>(&device, config.clone(), shared.clone(), to_rx, back_tx, arr_rx, arr_back_tx),
            _ => Err("unsupported sample format".to_string()),
        };
        if let Ok(stream) = res {
            if stream.play().is_ok() {
                self.rate = config.sample_rate;
                self.stream = Some(stream);
                self.to_audio = Some(to_tx);
                self.from_audio = Some(back_rx);
                self.to_arr = Some(arr_tx);
                self.from_arr = Some(arr_back_rx);
            }
        }
    }
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    shared: Arc<Shared>,
    mut songs_in: Consumer<Arc<Song>>,
    mut songs_back: Producer<Arc<Song>>,
    mut arr_in: Consumer<Arc<Arrangement>>,
    mut arr_back: Producer<Arc<Arrangement>>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = (config.channels as usize).max(1);
    let rate = config.sample_rate as f32;
    let mut engine = Engine::new();
    let mut scratch = vec![0f32; MAX_BLOCK * 2];
    let sh_cb = shared.clone();
    let sh_err = shared;
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                while let Ok(song) = songs_in.pop() {
                    if let Some(old) = engine.load(Some(song)) {
                        if let Err(rtrb::PushError::Full(o)) = songs_back.push(old) {
                            std::mem::forget(o);
                        }
                    }
                }
                while let Ok(arr) = arr_in.pop() {
                    if let Some(old) = engine.set_arrangement(Some(arr)) {
                        if let Err(rtrb::PushError::Full(o)) = arr_back.push(old) {
                            std::mem::forget(o);
                        }
                    }
                }
                let frames = data.len() / channels;
                let mut f0 = 0;
                while f0 < frames {
                    let n = (frames - f0).min(MAX_BLOCK);
                    engine.render(&sh_cb, rate, &mut scratch[..n * 2]);
                    for i in 0..n {
                        let (l, r) = (scratch[i * 2], scratch[i * 2 + 1]);
                        let frame = &mut data[(f0 + i) * channels..(f0 + i + 1) * channels];
                        for (c, s) in frame.iter_mut().enumerate() {
                            let v = if channels == 1 {
                                (l + r) * 0.5
                            } else if c == 0 {
                                l
                            } else if c == 1 {
                                r
                            } else {
                                0.0
                            };
                            *s = T::from_sample(v);
                        }
                    }
                    f0 += n;
                }
            },
            move |err| {
                if err.kind() != ErrorKind::Xrun {
                    sh_err.device_lost.store(true, Relaxed);
                }
            },
            None,
        )
        .map_err(|e| e.to_string())
}
