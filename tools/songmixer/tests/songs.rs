use songmixer::arrange::{Arrangement, BarState, PartArrange, SongNotes};
use songmixer::synth::{Engine, MAX_VOICES, PAUSED, PLAYING, STOPPED, Shared};
use songmixer::{load_song, mix, vfi};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;

fn open() -> Option<vfi::Vfi> {
    let iso = vfi::find_iso(&[])?;
    Some(vfi::Vfi::open(&iso).expect("open disc"))
}

fn render(song: &Arc<songmixer::song::Song>, secs: f32, rate: f32, setup: &dyn Fn(&Shared)) -> Vec<f32> {
    let sh = Shared::new();
    setup(&sh);
    sh.transport.store(PLAYING, Relaxed);
    let mut e = Engine::new();
    e.limiter = false;
    e.load(Some(song.clone()));
    let frames = (secs * rate) as usize;
    let mut out = vec![0f32; frames * 2];
    for ch in out.chunks_mut(480 * 2) {
        e.render(&sh, rate, ch);
    }
    out
}

#[test]
fn every_song_parses_and_finds_tones() {
    let Some(v) = open() else {
        eprintln!("SKIP: no disc image");
        return;
    };
    let songs = mix::list_songs(&v);
    println!("songs: {}", songs.len());
    assert!(songs.len() >= 60);
    let mut total_notes = 0u64;
    let mut total_miss = 0u64;
    let mut nobank = vec![];
    let mut nomarker = vec![];
    let mut cc99 = std::collections::BTreeSet::new();
    for s in &songs {
        match load_song(&v, &s.id) {
            Ok(song) => {
                total_notes += song.note_count as u64;
                total_miss += song.miss_count as u64;
                if song.miss_count > 0 {
                    println!("MISS {:28} bank {:24} notes {:6} misses {:5} distinct {:?}", s.id, song.bank_name, song.note_count, song.miss_count, &song.misses[..song.misses.len().min(6)]);
                }
                if !song.loop_markers {
                    nomarker.push(s.id.clone());
                }
                for x in &song.midi.cc99_values {
                    cc99.insert(*x);
                }
                assert!(!song.channels.is_empty(), "{} has no channels", s.id);
            }
            Err(e) if e.contains("No sound bank") => nobank.push(s.id.clone()),
            Err(e) => panic!("{}: {e}", s.id),
        }
    }
    println!("total notes {total_notes}, notes without a tone {total_miss}");
    println!("songs without a bank: {nobank:?}");
    println!("songs without loop markers: {nomarker:?}");
    println!("CC99 values seen: {cc99:?}");
    assert!(nobank.is_empty());
}

#[test]
fn offline_render_and_channel_removal() {
    let Some(v) = open() else { return };
    for id in ["s_18_156bpm", "s_3_update", "b_1_white_brass"] {
        let song = load_song(&v, id).unwrap();
        let rate = 44100.0;
        let all = render(&song, 10.0, rate, &|sh| sh.crouch.store(true, Relaxed));
        assert!(all.iter().all(|x| x.is_finite()), "NaN in {id}");
        let peak = all.iter().fold(0f32, |m, x| m.max(x.abs()));
        let rms = (all.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / all.len() as f64).sqrt();
        println!("{id}: peak {peak:.3} rms {rms:.4} channels {}", song.channels.len());
        assert!(rms > 0.001, "{id} is silent");
        assert!(peak < 8.0);
        let mut worst = 0f32;
        for ci in &song.channels {
            let c = (ci.channel - 1) as usize;
            let muted = render(&song, 10.0, rate, &|sh| sh.set_vol(c, 0.0));
            let only = render(&song, 10.0, rate, &|sh| sh.solo.store(1 << c, Relaxed));
            let mut d = 0f32;
            let mut lvl = 0f32;
            for i in 0..all.len() {
                d = d.max((all[i] - muted[i] - only[i]).abs());
                lvl = lvl.max(only[i].abs());
            }
            println!("   ch {:2} {:22} alone peak {:.3}  |all - muted - alone| max {:.2e}", ci.channel, ci.default_name, lvl, d);
            worst = worst.max(d);
        }
        assert!(worst < 1e-4, "{id}: channel muting is not exact ({worst})");
    }
}

#[test]
fn whole_songs_every_channel_sounds() {
    let Some(v) = open() else { return };
    let mut total = 0;
    let mut silent_list = vec![];
    for s in mix::list_songs(&v) {
        let song = load_song(&v, &s.id).unwrap();
        let sh = Shared::new();
        sh.transport.store(PLAYING, Relaxed);
        let mut e = Engine::new();
        e.load(Some(song.clone()));
        let mut buf = vec![0f32; 480 * 2];
        let mut mx = [0f32; 16];
        let mut peak = 0f32;
        let mut maxv = 0;
        let calls = (song.length() * 100.0) as usize + 10;
        for _ in 0..calls {
            e.render(&sh, 48000.0, &mut buf);
            for c in 0..16 {
                mx[c] = mx[c].max(sh.activity(c));
            }
            peak = peak.max(buf.iter().fold(0f32, |m, x| m.max(x.abs())));
            maxv = maxv.max(sh.voices.load(Relaxed));
            assert!(buf.iter().all(|x| x.is_finite()));
        }
        assert!(peak <= 1.0 + 1e-6, "{} clips: {peak}", s.id);
        assert!(maxv <= 48);
        for ci in &song.channels {
            total += 1;
            if mx[(ci.channel - 1) as usize] < 1e-5 {
                silent_list.push(format!("{}:ch{}", s.id, ci.channel));
            }
        }
    }
    println!("channels checked {total}, never audible over one full loop: {} {:?}", silent_list.len(), silent_list);
}

#[test]
fn normal_mode_ignores_sliders_and_fades() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let c = (song.channels[0].channel - 1) as usize;
    let normal = render(&song, 4.0, 48000.0, &|sh| {
        sh.crouch.store(false, Relaxed);
        sh.set_vol(c, 0.0);
    });
    let orig = render(&song, 4.0, 48000.0, &|sh| sh.crouch.store(false, Relaxed));
    let d = normal.iter().zip(&orig).fold(0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(d < 1e-6, "normal mode must play the original: {d}");
}

#[test]
fn pause_and_stop_do_not_click() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let sh = Shared::new();
    sh.transport.store(PLAYING, Relaxed);
    let rate = 48000.0;
    let mut e = Engine::new();
    e.load(Some(song));
    let mut buf = vec![0f32; 480 * 2];
    for _ in 0..200 {
        e.render(&sh, rate, &mut buf);
    }
    let pos_before = sh.position();
    assert!(pos_before > 1.0);
    sh.transport.store(PAUSED, Relaxed);
    let mut worst = 0f32;
    let mut last = buf[buf.len() - 2];
    for _ in 0..10 {
        e.render(&sh, rate, &mut buf);
        for f in buf.chunks(2) {
            worst = worst.max((f[0] - last).abs());
            last = f[0];
        }
    }
    assert!(buf.iter().all(|x| *x == 0.0), "paused must be silent");
    let held = sh.position();
    e.render(&sh, rate, &mut buf);
    assert_eq!(held, sh.position(), "pause holds the position");
    println!("largest sample step while pausing: {worst:.4}");
    assert!(worst < 0.1);
    sh.transport.store(STOPPED, Relaxed);
    for _ in 0..5 {
        e.render(&sh, rate, &mut buf);
    }
    assert_eq!(sh.position(), 0.0, "stop resets to the start");
    // loop: run past the end and check position stays inside the loop
    sh.transport.store(PLAYING, Relaxed);
    let len = sh.length();
    for _ in 0..((len + 5.0) * 100.0) as usize {
        e.render(&sh, rate, &mut buf);
    }
    assert!(sh.position() < len + 0.1);
}

#[test]
fn level_names_cannot_escape() {
    for bad in ["..\\..\\evil", "../x", "C:\\Windows\\x", "con", "a/b\\c", "", "   ", "....", "nul.txt"] {
        let n = mix::safe_name(bad, "song_1");
        assert!(!n.contains('/') && !n.contains('\\') && !n.contains(':') && !n.contains('.'), "{bad} -> {n}");
        assert!(!n.is_empty());
    }
    assert_eq!(mix::safe_name("", "s_18_156bpm"), "s_18_156bpm");
    assert_eq!(mix::safe_name("seaside_a", "x"), "seaside_a");
}

fn tmp_dir(name: &str) -> PathBuf {
    let base = std::env::var("MIX1_TMP").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    let d = base.join(format!("{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

fn sample_file(song: &str, level: &str, vol: f64) -> mix::MixFile {
    mix::MixFile {
        version: 1,
        song: song.into(),
        level: level.into(),
        mixes: mix::Mixes { crouch: mix::Mix { fade_ms: 400, channels: vec![mix::ChanMix { channel: 1, name: "Drum kit".into(), volume: vol, parts: vec![] }] } },
    }
}

#[test]
fn save_load_rename_protect() {
    let dir = tmp_dir("mixsave");
    let a = sample_file("s_18_156bpm", "seaside_a", 0.35);
    let p = mix::save(&dir, &a, None).unwrap();
    assert!(p.ends_with("seaside_a.json"));
    assert!(!dir.join("seaside_a.json.tmp").exists());
    let text = std::fs::read_to_string(&p).unwrap();
    assert!(text.contains("\"fadeMs\": 400"));
    let (fp, back) = mix::find_for_song(&dir, "s_18_156bpm").unwrap();
    assert_eq!(fp, p);
    assert_eq!(back.mixes.crouch.channels[0].volume, 0.35);
    // rename: the old file goes away
    let b = sample_file("s_18_156bpm", "seaside_b", 0.5);
    let p2 = mix::save(&dir, &b, Some(&p)).unwrap();
    assert!(!p.exists() && p2.exists());
    assert_eq!(mix::scan(&dir).len(), 1);
    // another song may not take that file name
    let c = sample_file("s_3_update", "seaside_b", 0.1);
    assert!(mix::save(&dir, &c, None).is_err());
    assert_eq!(mix::find_for_song(&dir, "s_18_156bpm").unwrap().1.mixes.crouch.channels[0].volume, 0.5);
    // traversal in the level name stays inside the folder
    let d = sample_file("s_3_update", "..\\..\\evil", 0.2);
    let p3 = mix::save(&dir, &d, None).unwrap();
    assert_eq!(p3.parent().unwrap(), dir);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn s_18_156bpm_parts() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let max_parts = [6, 2, 2, 5, 2, 6, 3, 1, 2, 1];
    for (idx, &max) in max_parts.iter().enumerate() {
        let ch_num = (idx + 1) as u8;
        let ci = song.channels.iter().find(|c| c.channel == ch_num).unwrap_or_else(|| panic!("missing ch {ch_num}"));
        assert!(
            !ci.parts.is_empty() && ci.parts.len() <= max,
            "ch {ch_num} parts = {}, expected 1..={max}",
            ci.parts.len()
        );
    }
    let ch1 = song.channels.iter().find(|c| c.channel == 1).unwrap();
    assert!(ch1.parts.iter().any(|p| p.samples.contains(&0x6aff0)), "ch 1 missing sample 0x6aff0");
}

#[test]
fn every_song_parts_valid() {
    let Some(v) = open() else { return };
    for s in mix::list_songs(&v) {
        let song = load_song(&v, &s.id).unwrap();
        for ci in &song.channels {
            assert!(!ci.parts.is_empty(), "{}: ch {} has no parts", s.id, ci.channel);
            for (pi, p) in ci.parts.iter().enumerate() {
                assert!(p.hits > 0, "{}: ch {} part {pi} has 0 hits", s.id, ci.channel);
                assert!(!p.samples.is_empty(), "{}: ch {} part {pi} has no samples", s.id, ci.channel);
                assert!(p.lo <= p.hi, "{}: ch {} part {pi} lo > hi", s.id, ci.channel);
            }
        }
        let mut prog = [0u8; 16];
        for e in &song.midi.events {
            let c = e.ch as usize;
            match e.kind {
                songmixer::midi::Kind::Program(p) => prog[c] = p,
                songmixer::midi::Kind::NoteOn { note, .. } => {
                    let Some(ci) = song.channels.iter().find(|ci| ci.channel == e.ch + 1) else { continue };
                    let Some(Some(rp)) = song.programs.get(prog[c] as usize) else { continue };
                    if rp.drum {
                        if note >= rp.first {
                            let t_idx = (note - rp.first) as usize;
                            if let Some(Some(t)) = rp.tones.get(t_idx) {
                                let part = song.part_for(c, prog[c], t_idx).unwrap_or_else(|| {
                                    panic!("{}: ch {} prog {} tone {t_idx} has no part", s.id, ci.channel, prog[c])
                                });
                                assert!((part as usize) < ci.parts.len(), "{}: ch {} invalid part {}", s.id, ci.channel, part);
                                assert!(
                                    ci.parts[part as usize].samples.contains(&t.addr),
                                    "{}: ch {} part {} missing sample {:#x}",
                                    s.id,
                                    ci.channel,
                                    part,
                                    t.addr
                                );
                            }
                        }
                    } else {
                        for (t_idx, t) in rp.tones.iter().enumerate() {
                            if let Some(t) = t {
                                if t.lo <= note && note <= t.hi {
                                    let part = song.part_for(c, prog[c], t_idx).unwrap_or_else(|| {
                                        panic!("{}: ch {} prog {} tone {t_idx} has no part", s.id, ci.channel, prog[c])
                                    });
                                    assert!((part as usize) < ci.parts.len(), "{}: ch {} invalid part {}", s.id, ci.channel, part);
                                    assert!(
                                        ci.parts[part as usize].samples.contains(&t.addr),
                                        "{}: ch {} part {} missing sample {:#x}",
                                        s.id,
                                        ci.channel,
                                        part,
                                        t.addr
                                    );
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

#[test]
fn part_muting_and_solo_exact() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let ch1 = song.channels.iter().find(|c| c.channel == 1).unwrap();
    let rate = 44100.0;
    let all = render(&song, 10.0, rate, &|sh| sh.crouch.store(true, Relaxed));
    let mut worst = 0f32;
    for p in 0..ch1.parts.len() {
        let muted = render(&song, 10.0, rate, &|sh| {
            sh.crouch.store(true, Relaxed);
            sh.set_part_vol(0, p, 0.0);
        });
        let only = render(&song, 10.0, rate, &|sh| {
            sh.crouch.store(true, Relaxed);
            sh.set_part_solo(0, p, true);
        });
        let mut d = 0f32;
        for i in 0..all.len() {
            d = d.max((all[i] - muted[i] - only[i]).abs());
        }
        worst = worst.max(d);
    }
    assert!(worst <= 1e-5, "part muting is not exact ({worst})");
}

#[test]
fn normal_mode_ignores_part_volumes() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let ch1 = song.channels.iter().find(|c| c.channel == 1).unwrap();
    let normal = render(&song, 4.0, 48000.0, &|sh| {
        sh.crouch.store(false, Relaxed);
        for p in 0..ch1.parts.len() {
            sh.set_part_vol(0, p, if p % 2 == 0 { 0.0 } else { 0.25 });
        }
    });
    let orig = render(&song, 4.0, 48000.0, &|sh| sh.crouch.store(false, Relaxed));
    let d = normal.iter().zip(&orig).fold(0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(d < 1e-6, "normal mode must ignore part volumes: {d}");
}

#[test]
fn mix_v1_load_and_v2_roundtrip() {
    let v1_json = r#"{
        "version": 1,
        "song": "s_18_156bpm",
        "level": "seaside_a",
        "mixes": {
            "crouch": {
                "fadeMs": 400,
                "channels": [
                    { "channel": 1, "name": "Drum kit", "volume": 0.4 }
                ]
            }
        }
    }"#;
    let v1: mix::MixFile = serde_json::from_str(v1_json).unwrap();
    assert_eq!(v1.version, 1);
    assert_eq!(v1.mixes.crouch.channels.len(), 1);
    assert_eq!(v1.mixes.crouch.channels[0].name, "Drum kit");
    assert_eq!(v1.mixes.crouch.channels[0].volume, 0.4);
    assert!(v1.mixes.crouch.channels[0].parts.is_empty());

    let dir = tmp_dir("mixv2");
    let v2 = mix::MixFile {
        version: 2,
        song: "s_18_156bpm".into(),
        level: "seaside_a".into(),
        mixes: mix::Mixes {
            crouch: mix::Mix {
                fade_ms: 400,
                channels: vec![
                    mix::ChanMix {
                        channel: 1,
                        name: "Drum kit".into(),
                        volume: 0.8,
                        parts: vec![
                            mix::PartMix { samples: vec![0x6aff0], low: 36, high: 36, name: "Kick".into(), volume: 0.5, mute: vec![], fill: vec![], pattern: None },
                            mix::PartMix { samples: vec![0x6b100, 0x6b200], low: 38, high: 42, name: "Snare".into(), volume: 1.0, mute: vec![], fill: vec![], pattern: None },
                        ],
                    },
                    mix::ChanMix {
                        channel: 2,
                        name: "Bass".into(),
                        volume: 0.75,
                        parts: vec![],
                    },
                ],
            },
        },
    };
    let p = mix::save(&dir, &v2, None).unwrap();
    let (_, back) = mix::find_for_song(&dir, "s_18_156bpm").unwrap();
    assert_eq!(back, v2);
    let saved_txt = std::fs::read_to_string(&p).unwrap();
    assert!(saved_txt.contains("\"parts\""));

    let mut bad = v2.clone();
    bad.mixes.crouch.channels[0].parts[0].volume = f64::NAN;
    assert!(mix::save(&dir, &bad, None).is_err());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn s_20_christmas_shared_program_parts_and_solo() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_20_christmas").unwrap();

    for ch_num in [5u8, 14u8] {
        let ci = song.channels.iter().find(|c| c.channel == ch_num).unwrap_or_else(|| panic!("missing ch {ch_num}"));
        let c = (ch_num - 1) as usize;
        let mut prog = 0u8;
        let mut hits = 0usize;
        for e in &song.midi.events {
            if e.ch as usize != c {
                continue;
            }
            match e.kind {
                songmixer::midi::Kind::Program(p) => prog = p,
                songmixer::midi::Kind::NoteOn { note, .. } => {
                    let Some(Some(rp)) = song.programs.get(prog as usize) else { continue };
                    if rp.drum {
                        if note >= rp.first {
                            let t_idx = (note - rp.first) as usize;
                            if let Some(Some(t)) = rp.tones.get(t_idx) {
                                let part = song.part_for(c, prog, t_idx).unwrap_or_else(|| {
                                    panic!("s_20_christmas ch {ch_num} prog {prog} tone {t_idx} has no part")
                                });
                                assert!(
                                    ci.parts[part as usize].samples.contains(&t.addr),
                                    "s_20_christmas ch {ch_num} part {part} missing sample {:#x}",
                                    t.addr
                                );
                                hits += 1;
                            }
                        }
                    } else {
                        for (t_idx, t) in rp.tones.iter().enumerate() {
                            if let Some(t) = t {
                                if t.lo <= note && note <= t.hi {
                                    let part = song.part_for(c, prog, t_idx).unwrap_or_else(|| {
                                        panic!("s_20_christmas ch {ch_num} prog {prog} tone {t_idx} has no part")
                                    });
                                    assert!(
                                        ci.parts[part as usize].samples.contains(&t.addr),
                                        "s_20_christmas ch {ch_num} part {part} missing sample {:#x}",
                                        t.addr
                                    );
                                    hits += 1;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        assert!(hits > 0, "s_20_christmas ch {ch_num} had no tone hits");
    }

    let ch5 = song.channels.iter().find(|c| c.channel == 5).unwrap();
    assert!(!ch5.parts.is_empty());
    let rate = 44100.0;
    let secs = (song.length() as f32).min(15.0);
    let all = render(&song, secs, rate, &|sh| sh.crouch.store(true, Relaxed));
    let muted = render(&song, secs, rate, &|sh| {
        sh.crouch.store(true, Relaxed);
        sh.set_part_vol(4, 0, 0.0);
    });
    let solo = render(&song, secs, rate, &|sh| {
        sh.crouch.store(true, Relaxed);
        sh.set_part_solo(4, 0, true);
    });
    let mut worst = 0f32;
    for i in 0..all.len() {
        worst = worst.max((solo[i] - (all[i] - muted[i])).abs());
    }
    assert!(worst <= 1e-5, "s_20_christmas ch 5 part 0 solo mismatch ({worst})");
}

fn render_with_arr(
    song: &Arc<songmixer::song::Song>,
    arr: Option<Arc<Arrangement>>,
    secs: f32,
    rate: f32,
    setup: &dyn Fn(&Shared),
) -> Vec<f32> {
    let sh = Shared::new();
    setup(&sh);
    sh.transport.store(PLAYING, Relaxed);
    let mut e = Engine::new();
    e.limiter = false;
    e.load(Some(song.clone()));
    if let Some(a) = arr {
        e.set_arrangement(Some(a));
    }
    let frames = (secs * rate) as usize;
    let mut out = vec![0f32; frames * 2];
    for ch in out.chunks_mut(480 * 2) {
        e.render(&sh, rate, ch);
    }
    out
}

#[test]
fn every_song_bars_and_hits_valid() {
    let Some(v) = open() else { return };
    for s in mix::list_songs(&v) {
        let song = load_song(&v, &s.id).unwrap();
        assert!(!song.bars.is_empty(), "{}: no bars", s.id);
        assert_eq!(song.bars[0].tick_start, 0, "{}: first bar must start at 0", s.id);
        for w in song.bars.windows(2) {
            assert_eq!(w[0].tick_end, w[1].tick_start, "{}: bars not contiguous in ticks", s.id);
            assert!((w[0].time_end - w[1].time_start).abs() < 1e-9, "{}: bars not contiguous in time", s.id);
        }
        let last_tick_end = song.bars.last().unwrap().tick_end;
        for e in &song.midi.events {
            if matches!(e.kind, songmixer::midi::Kind::NoteOn { .. }) {
                let b = song.bar_of_note(e.tick);
                assert!(b < song.bars.len(), "{}: bar_of_note out of bounds", s.id);
                assert!(e.tick < last_tick_end, "{}: note at tick {} past last bar {}", s.id, e.tick, last_tick_end);
            }
        }
        for ci in &song.channels {
            for (pi, p) in ci.parts.iter().enumerate() {
                assert_eq!(p.bar_hits.len(), song.bars.len(), "{}: ch {} part {pi} bar_hits len mismatch", s.id, ci.channel);
                let sum: u32 = p.bar_hits.iter().sum();
                assert_eq!(sum, p.hits, "{}: ch {} part {pi} bar_hits sum {sum} != hits {}", s.id, ci.channel, p.hits);
            }
        }
    }
}

#[test]
fn mute_bars_matches_part_volume_zero_and_preserves_before() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let notes = SongNotes::extract(&song);
    let num_bars = song.bars.len();
    let rate = 44100.0;

    let mut all_muted: Vec<Vec<PartArrange>> = song
        .channels
        .iter()
        .map(|ci| {
            let c0 = (ci.channel - 1) as usize;
            (0..ci.parts.len())
                .map(|pi| PartArrange::new(num_bars, notes.ch_notes[c0][pi].default_pattern))
                .collect()
        })
        .collect();
    all_muted[0][0].bars.fill(BarState::Muted);
    let arr_all = Arrangement::build(&song, &notes, &all_muted);

    let by_mute = render_with_arr(&song, Some(arr_all), 10.0, rate, &|sh| {
        sh.crouch.store(true, Relaxed);
    });
    let by_vol = render_with_arr(&song, None, 10.0, rate, &|sh| {
        sh.crouch.store(true, Relaxed);
        sh.set_part_vol(0, 0, 0.0);
    });
    let diff_all = by_mute.iter().zip(&by_vol).fold(0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(diff_all <= 1e-4, "muting all bars != part volume 0 ({diff_all})");

    // Mute one bar (first non-empty bar >= 2) and verify nothing changes before it
    let target_bar = (2..num_bars).find(|&b| song.channels[0].parts[0].bar_hits[b] > 0).unwrap();
    let mut one_muted: Vec<Vec<PartArrange>> = song
        .channels
        .iter()
        .map(|ci| {
            let c0 = (ci.channel - 1) as usize;
            (0..ci.parts.len())
                .map(|pi| PartArrange::new(num_bars, notes.ch_notes[c0][pi].default_pattern))
                .collect()
        })
        .collect();
    one_muted[0][0].bars[target_bar] = BarState::Muted;
    let arr_one = Arrangement::build(&song, &notes, &one_muted);

    let safe_t = song.midi.tick_to_time(song.bars[target_bar].tick_start.saturating_sub(41));
    let secs = (safe_t as f32 + 1.0).min(12.0);
    let orig = render_with_arr(&song, None, secs, rate, &|sh| sh.crouch.store(true, Relaxed));
    let muted_one = render_with_arr(&song, Some(arr_one), secs, rate, &|sh| sh.crouch.store(true, Relaxed));
    let safe_frames = ((safe_t * rate as f64) as usize).min(orig.len() / 2);
    let diff_before = orig[..safe_frames * 2]
        .iter()
        .zip(&muted_one[..safe_frames * 2])
        .fold(0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(diff_before <= 1e-6, "muting bar {target_bar} changed audio before that bar ({diff_before})");
}

#[test]
fn fill_hihat_gaps_and_loop_wraps() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let notes = SongNotes::extract(&song);
    let num_bars = song.bars.len();
    let ch1_idx = song.channels.iter().position(|c| c.channel == 1).unwrap();
    let hihat_idx = song.channels[ch1_idx]
        .parts
        .iter()
        .position(|p| p.samples.contains(&0x59c30))
        .expect("hi-hat 0x59c30 not found in ch 1");

    let mut state: Vec<Vec<PartArrange>> = song
        .channels
        .iter()
        .map(|ci| {
            let c0 = (ci.channel - 1) as usize;
            (0..ci.parts.len())
                .map(|pi| PartArrange::new(num_bars, notes.ch_notes[c0][pi].default_pattern))
                .collect()
        })
        .collect();
    for b in 0..num_bars {
        if song.channels[ch1_idx].parts[hihat_idx].bar_hits[b] == 0 {
            state[ch1_idx][hihat_idx].bars[b] = BarState::Filled;
        }
    }
    let arr = Arrangement::build(&song, &notes, &state);
    let rate = 44100.0;
    let secs = song.length() as f32;
    let solo_fill = render_with_arr(&song, Some(arr.clone()), secs, rate, &|sh| {
        sh.crouch.store(true, Relaxed);
        sh.set_part_solo(0, hihat_idx, true);
    });
    let solo_orig = render_with_arr(&song, None, secs, rate, &|sh| {
        sh.crouch.store(true, Relaxed);
        sh.set_part_solo(0, hihat_idx, true);
    });

    for b in 0..num_bars {
        let t0 = song.bars[b].time_start;
        let t1 = song.bars[b].time_end.min(song.loop_end);
        if t1 - t0 < 0.05 {
            continue;
        }
        let f0 = (t0 * rate as f64) as usize;
        let f1 = ((t1 * rate as f64) as usize).min(solo_fill.len() / 2);
        let peak = solo_fill[f0 * 2..f1 * 2].iter().fold(0f32, |m, x| m.max(x.abs()));
        if song.channels[ch1_idx].parts[hihat_idx].bar_hits[b] == 0 {
            assert!(peak > 1e-4, "filled bar {b} is silent");
        } else if b > 0 && song.channels[ch1_idx].parts[hihat_idx].bar_hits[b - 1] > 0 {
            let diff = solo_fill[f0 * 2..f1 * 2]
                .iter()
                .zip(&solo_orig[f0 * 2..f1 * 2])
                .fold(0f32, |m, (a, b)| m.max((a - b).abs()));
            assert!(diff <= 1e-4, "playing bar {b} was altered by fill ({diff})");
        }
    }

    // 3 loop wraps: no stuck voices
    let sh = Shared::new();
    sh.crouch.store(true, Relaxed);
    sh.transport.store(PLAYING, Relaxed);
    let mut e = Engine::new();
    e.load(Some(song.clone()));
    e.set_arrangement(Some(arr));
    let mut buf = vec![0f32; 480 * 2];
    let calls = ((song.length() * 3.1) * rate as f64 / 480.0) as usize + 10;
    for _ in 0..calls {
        e.render(&sh, rate, &mut buf);
        assert!(e.voice_count() < MAX_VOICES);
    }
    sh.transport.store(STOPPED, Relaxed);
    for _ in 0..30 {
        e.render(&sh, rate, &mut buf);
    }
    assert_eq!(e.voice_count(), 0, "voices stuck after 3 loop wraps + stop");
}

#[test]
fn normal_mode_ignores_arrangement() {
    let Some(v) = open() else { return };
    let song = load_song(&v, "s_18_156bpm").unwrap();
    let notes = SongNotes::extract(&song);
    let num_bars = song.bars.len();
    let mut state: Vec<Vec<PartArrange>> = song
        .channels
        .iter()
        .map(|ci| {
            let c0 = (ci.channel - 1) as usize;
            (0..ci.parts.len())
                .map(|pi| PartArrange::new(num_bars, notes.ch_notes[c0][pi].default_pattern))
                .collect()
        })
        .collect();
    for ch in &mut state {
        for p in ch.iter_mut() {
            for (b, st) in p.bars.iter_mut().enumerate() {
                *st = if b % 3 == 0 { BarState::Muted } else if b % 3 == 1 { BarState::Filled } else { BarState::Original };
            }
        }
    }
    let arr = Arrangement::build(&song, &notes, &state);
    let with_arr = render_with_arr(&song, Some(arr), 6.0, 48000.0, &|sh| sh.crouch.store(false, Relaxed));
    let no_arr = render_with_arr(&song, None, 6.0, 48000.0, &|sh| sh.crouch.store(false, Relaxed));
    let d = with_arr.iter().zip(&no_arr).fold(0f32, |m, (a, b)| m.max((a - b).abs()));
    assert!(d <= 1e-5, "normal mode must ignore arrangement ({d})");
}

#[test]
fn mix_v3_roundtrip_and_v1_v2_compat() {
    let dir = tmp_dir("mixv3");
    let v3 = mix::MixFile {
        version: 3,
        song: "s_18_156bpm".into(),
        level: "seaside_a".into(),
        mixes: mix::Mixes {
            crouch: mix::Mix {
                fade_ms: 400,
                channels: vec![
                    mix::ChanMix {
                        channel: 1,
                        name: "Drum kit".into(),
                        volume: 0.8,
                        parts: vec![
                            mix::PartMix {
                                samples: vec![0x6aff0],
                                low: 36,
                                high: 36,
                                name: "Kick".into(),
                                volume: 0.5,
                                mute: vec![mix::TickRange { start_tick: 480, end_tick: 2400 }],
                                fill: vec![mix::TickRange { start_tick: 2400, end_tick: 4320 }],
                                pattern: Some(mix::TickRange { start_tick: 480, end_tick: 960 }),
                            },
                        ],
                    },
                    mix::ChanMix {
                        channel: 2,
                        name: "Bass".into(),
                        volume: 1.0,
                        parts: vec![mix::PartMix {
                            samples: vec![0x12340],
                            low: 28,
                            high: 52,
                            name: "Note C1 to E3".into(),
                            volume: 1.0,
                            mute: vec![mix::TickRange { start_tick: 0, end_tick: 480 }],
                            fill: vec![],
                            pattern: None,
                        }],
                    },
                ],
            },
        },
    };
    let p = mix::save(&dir, &v3, None).unwrap();
    let (_, back) = mix::find_for_song(&dir, "s_18_156bpm").unwrap();
    assert_eq!(back, v3);
    let txt = std::fs::read_to_string(&p).unwrap();
    assert!(txt.contains("\"startTick\""));
    assert!(txt.contains("\"endTick\""));
    assert!(txt.contains("\"mute\""));
    assert!(txt.contains("\"fill\""));
    assert!(txt.contains("\"pattern\""));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn classify_groups_and_order() {
    assert!(mix::SongGroup::ToMix < mix::SongGroup::Mixed);
    assert!(mix::SongGroup::Mixed < mix::SongGroup::Unnamed);

    // No saved file: known level -> ToMix, unknown -> Unnamed
    assert_eq!(mix::classify_song("s_18_156bpm", None), (Some("seaside_a".into()), mix::SongGroup::ToMix));
    assert_eq!(mix::classify_song("s_99_unknown", None), (None, mix::SongGroup::Unnamed));

    // Saved name wins over built-in; empty saved level falls back to built-in
    let named_known = sample_file("s_18_156bpm", "Beach", 1.0);
    assert_eq!(mix::classify_song("s_18_156bpm", Some(&named_known)), (Some("Beach".into()), mix::SongGroup::ToMix));
    let empty_known = sample_file("s_18_156bpm", "", 1.0);
    assert_eq!(mix::classify_song("s_18_156bpm", Some(&empty_known)), (Some("seaside_a".into()), mix::SongGroup::ToMix));

    // Named only, and renamed instruments alone are not a mix
    let renamed_only = mix::MixFile {
        version: 3,
        song: "s_99_unknown".into(),
        level: "Custom Stage".into(),
        mixes: mix::Mixes {
            crouch: mix::Mix {
                fade_ms: 400,
                channels: vec![mix::ChanMix {
                    channel: 1,
                    name: "My Renamed Drums".into(),
                    volume: 1.0,
                    parts: vec![mix::PartMix {
                        samples: vec![0x100],
                        low: 36,
                        high: 36,
                        name: "My Renamed Kick".into(),
                        volume: 1.0,
                        mute: vec![],
                        fill: vec![],
                        pattern: None,
                    }],
                }],
            },
        },
    };
    assert_eq!(mix::classify_song("s_99_unknown", Some(&renamed_only)), (Some("Custom Stage".into()), mix::SongGroup::ToMix));

    let mut unnamed_renamed = renamed_only.clone();
    unnamed_renamed.level.clear();
    assert_eq!(mix::classify_song("s_99_unknown", Some(&unnamed_renamed)), (None, mix::SongGroup::Unnamed));

    // Channel volume changed -> Mixed
    let ch_vol = sample_file("s_99_unknown", "Custom Stage", 0.75);
    assert_eq!(mix::classify_song("s_99_unknown", Some(&ch_vol)), (Some("Custom Stage".into()), mix::SongGroup::Mixed));

    // Part volume changed -> Mixed
    let mut part_vol = renamed_only.clone();
    part_vol.mixes.crouch.channels[0].parts[0].volume = 0.5;
    assert_eq!(mix::classify_song("s_99_unknown", Some(&part_vol)), (Some("Custom Stage".into()), mix::SongGroup::Mixed));

    // Mute only -> Mixed
    let mut mute_only = renamed_only.clone();
    mute_only.mixes.crouch.channels[0].parts[0].mute.push(mix::TickRange { start_tick: 0, end_tick: 480 });
    assert_eq!(mix::classify_song("s_99_unknown", Some(&mute_only)), (Some("Custom Stage".into()), mix::SongGroup::Mixed));

    // Fill only -> Mixed
    let mut fill_only = renamed_only.clone();
    fill_only.mixes.crouch.channels[0].parts[0].fill.push(mix::TickRange { start_tick: 480, end_tick: 960 });
    assert_eq!(mix::classify_song("s_99_unknown", Some(&fill_only)), (Some("Custom Stage".into()), mix::SongGroup::Mixed));
}

#[test]
fn newest_file_wins_and_broken_json_skipped() {
    use std::time::{Duration, SystemTime};
    let dir = tmp_dir("mixnewest");
    std::fs::create_dir_all(&dir).unwrap();

    let old_path = dir.join("old_name.json");
    let new_path = dir.join("new_name.json");
    let broken_path = dir.join("broken.json");

    let old_file = sample_file("s_99_test", "OldLevel", 1.0);
    let new_file = sample_file("s_99_test", "NewLevel", 0.5);
    std::fs::write(&old_path, serde_json::to_string_pretty(&old_file).unwrap()).unwrap();
    std::fs::write(&new_path, serde_json::to_string_pretty(&new_file).unwrap()).unwrap();
    std::fs::write(&broken_path, "{not valid json").unwrap();

    let t_old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    let t_new = SystemTime::UNIX_EPOCH + Duration::from_secs(2_000_000);
    std::fs::File::options().write(true).open(&old_path).unwrap().set_modified(t_old).unwrap();
    std::fs::File::options().write(true).open(&new_path).unwrap().set_modified(t_new).unwrap();

    let scanned = mix::scan(&dir);
    assert_eq!(scanned.len(), 2);
    assert_eq!(scanned[0].1.level, "NewLevel");

    let (found_path, found) = mix::find_for_song(&dir, "s_99_test").unwrap();
    assert_eq!(found_path, new_path);
    assert_eq!(found.level, "NewLevel");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn natural_number_order_and_song_sort() {
    use std::cmp::Ordering;
    assert_eq!(mix::nat_cmp("boss2", "boss10"), Ordering::Less);
    assert_eq!(mix::nat_cmp("Boss2", "boss10"), Ordering::Less);
    assert_eq!(mix::nat_cmp("boss10", "boss2"), Ordering::Greater);

    let mut items = vec![
        (Some("boss10"), "b_10"),
        (Some("Boss2"), "b_2"),
        (Some("boss2"), "b_1"),
        (Some("alpha"), "s_10"),
        (Some("Alpha"), "s_2"),
    ];
    items.sort_by(|a, b| mix::cmp_song_items(a.0, a.1, b.0, b.1));
    assert_eq!(
        items,
        vec![
            (Some("Alpha"), "s_2"),
            (Some("alpha"), "s_10"),
            (Some("boss2"), "b_1"),
            (Some("Boss2"), "b_2"),
            (Some("boss10"), "b_10"),
        ]
    );
}
