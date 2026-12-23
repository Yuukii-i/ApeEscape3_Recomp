# Golden PCSX2 data (Task AE) - collected 2026-10-23. Boot order: loading -> memory card screen -> SCEA (plain image+sound, NOT an FMV) -> dolby FMV (new_dolby_pl2.str) -> intro FMV -> title. F/G/0x772180 ctx belong to the FMV player (first user: dolby FMV).
Method: pcsx2 MCP (DebugServer). `pcsx2_continue` is non-blocking and there is NO hit counter, so
per-5s hit counts were NOT measured; one-hit-at-a-time sampling with EE cycle stamps instead.
Values are [pcsx2] observed unless tagged [INFERRED]. Reference run has no memory card.

## 2 Smoke test
bp 0x24C64C hit with ra=0x24C77C (in your ra list). Tools: connect, set_breakpoint, continue (async),
status (PC+cycles), evaluate (reg), read_memory (u32_array), disassemble, clear_all_breakpoints.

## 3a F entry 0x24C164 (hit right after G, +35 cycles)
a0=0x772180 a1=2 a2=0 s0=0x772180(=a0) s1=2 ra=0x24CEA8
F ctx @0x772180: [+8]=9 (STATE) [+C]=1 [+48]=0x018A7E20 [+4C]=0x018B7200 [+50]=2 [+58]=0x17800 [+5C]=0xFB
 [+60]=2 [+64]=2 [+68]=0x4000 [+6C]=0 [+70]=4 ; [0x018A7E20]=0x12,[+4]=8 ; [0x018B7210]=4
Flags: byte[0x72C7A0]=1 byte[0x72D3A0]=1 word[0x635480]=0
F hits once per frame (G->F, same frame, +35 cycles). Sampled frame gaps: 2.8M and 7.0M cycles.
## 3b G entry 0x24CE28: a0=2 a1=0 ra=0x4E2E00
## 3c counts: NOT MEASURED. Observed in 4 consecutive frames: 0x24BDC8 and 0x24C24C never hit (once at
   FMV start only); 0x24C620,0x24C64C,0x24C650 hit every sampled frame; 0x24C680 hit in 2 of 3.
   One sampled 620->64C->650 pass had no G/F entry before it (loop reached by a path other than F entry?) OPEN.
   Frame order: G -> F(+35) -> 24C620(+66) -> 24C64C(+3, ra=24CEA8) -> 24C650(+1) -> 24C680(+25).

## 3d Control-flow of F for state 9 (native disasm) -- CORRECTION to earlier static outline
F is a state machine: [s0+8]; jr table[0x6EAFBC]: 0:24C2B8 1:24C1DC 2:24C310 3:24C37C 4:24C408 5:24C430
 6,7:24C4A4 8:24C4C0 9:24C4F8 10:24C2B8. Shared epilogue 24C2B8..24C2D4 (jr ra).
State 9 @24C4F8: s5=1; t7=[s0+4C]; beqz -> 24C784 (alt exit).
 s2=[s0+60]+a1; if [0x635480]==1 s2=24B840(s2). t6=[s0+70] < [[s0+48]+4]; if so:
 t7=[[s0+4C]+0x10] (clamped >=0); if (t7 < s2) -> 24C690 (alt) ; else fallthrough 24C560.
 24C560: bnez s5 -> 24C61C ; 24C61C: lb[0x72D3A0] bnez -> 24C64C (else one-time init: [0x72D448]=0x6AF328, flag=1).
 24C64C: a1=s1; v0=func_508684(a0=0x72D448,a1); v0==0 -> 24C568 (s5=0 path); s1=v0.
 24C668: lbu [s1+0xC]==0 -> 24C61C ; else 24C680: jalr [[s1]+0xC](s1, s3, s2-s3); 24C688: b 24C620 (loop).
 NOTE 24C680 is a VIRTUAL call, not jal 31A240. PCSX2: target t7=0x57F2DC, s1=0x741918, s2=4, s3=2.
 List: [0x72D448]=0x6AF328 [0x72D44C]=0x741918 ; node @0x741918: vtbl=0x6B1910 next=0x741918 prev=0x741918 [+C]=1
 (single-element circular list). func_508684(list,0) returns list->[+4] (first node).

## 3e Branch outcomes, F entry -> 24C680 (one frame, derived from regs/mem above; 9 branches)
24C190 bnez lb[72C7A0]=1 TAKEN | 24C1BC beqz state>=11 NOT | 24C1D4 jr -> 24C4F8 (state 9)
24C500 beqz [s0+4C]!=0 NOT | 24C518 bne [635480]=0!=1 TAKEN | 24C53C beqz (4<8)=1 NOT
24C558 bnez (4<s2=4)=0 NOT (BORDERLINE: equal) | 24C560 bnez s5=1 TAKEN | 24C624 bnez flag=1 TAKEN -> 24C64C
24C658 bnez v0!=0 TAKEN | 24C66C beqz [s1+C]=1 NOT | 24C680 jalr 0x57F2DC

## 4 State-word writer trace (watchpoint onchange @0x772188, reference boot -> 1st FMV; 2026-10-23)
Order of writes (pc = store instr, value = new state, ra at break):
 0x24BB20 sw zero,8(a0)  -> 0   init ctor, ra=4E2774
 0x24BD40 sw t7,8(s1)    -> 1   ra=24BD34
 0x24C2B4 (F, via 24C304)-> 5   ra=24C300   (state 1 path, not via state 2)
 0x24C2B4 (F, state 5)   -> 6   ra=24C46C
 0x24CE24 sw t7,8(s1)    -> 7   ra=24CE14   OUTSIDE F: code @24CE0C: jal 24CBFC(v0); bnez v0 -> fail(-2); else state=7
 0x24CBB8 sw t6,8(s0)    -> 9   (~2.4k cycles after the 7 write, same call chain) in func 24CB38:
    if state==7 && byte[s0+7C]!=0 && func_3F75E8([s0+30])==0 { 3F7590([s0+30],100); 3F7150([s0+30],[s0+80]*[0x6EB000]);
    [s0+60]=[s0+64]=0; state = ([s0+84]==0)?9:8 }
func 24CBFC(ctx): readiness check of 2 async slots [ctx+0x10] and [ctx+0xC] via func_1DA880(0x771798,slot,0,0)==1; slot<0 counts as done;
    returns 0 = all done. pcsx2: both slots == -1 at that time.
ctx at state 9: [+7C]=1 [+7D]=1 [+30]=0x01900E00 [+80]=0x3F333333(f32) [+84]=0 [+14]=0 [+10]=-1.

## 5 Command 16 (2nd reference boot, cond bp 0x24CD04 a1==0x10; 2026-10-23)
Hit: a0=0x01900E00 (decoder obj == [ctx+0x30]) a1=0x10 a2=0 a3=0 ra=0x3F7A74 (jalr inside func 3F7A18 <- 3F7E38 <- F state 6 handler 24C4A4).
ctx 0x772180 at that moment: [+8]=6 [+C]=-1 [+10]=-1 (=> 24CBFC returns 0). (state-9 snapshot later: [+C]=1 [+10]=0.)
3F7A18(obj): command ring: head=[obj+0x228]=3 tail=[obj+0x22C]=4; entry i: a1=[obj+0xA0+0xC*i+8], a2=[..+0xC], a3=[obj+0xB0+0xC*i];
  calls fnptr [gp-0x7A60]=0x24CD04(obj,a1,a2,a3); v0<0 -> 3F7B58 (retry/keep entry; dispatcher returns -2 when 24CBFC!=0).
1DA880(mgr=0x771798,h,wait,x): h&0x60000000==0 -> dev=[mgr+0xC]?:[mgr+4]=0x771B88 (vtbl 0x6AD4B0), vtbl[1]=0x1DC650:
  slot=dev+h*16+0x34 -> 1DC578(dev,slot,wait): wait=0 -> pump 1DD010(dev), done iff [slot+8]<0 (wait!=0 loops until <0). For h=1: slot=0x771BCC.

## 6 Async job lifecycle, 3rd reference boot (watchpoints onchange @0x77218C=[ctx+0xC], @0x771BD4=slot1+8; cycles = EE cycle counter)
 131.87M 0x24BB24  ctor writes [ctx+0xC]; 132.11M 0x24BCBC (ra 31A0AC); 132.14M 0x1DC80C sw v0,(s3): job0 submit via 24BC48->1DACF8->1DAC20->1DC7BC, handle v0=0 (chain: 319F38->24BC48)
 195.83M F 0x24C21C [+C]=-1 ; 195.84M 0x1DC9B8 [+C]=handle 0 via F 0x24C2F8 -> 1DB074 -> 1DAF20 -> 1DC968 ; 205.67M F 0x24C474 [+C]=-1 (state 5 -> 6)
 215.5143M 0x1DCC70 sw v0,(s2): [ctx+0xC]=1 (job1 submit, chain 1DB3E4 -> 1DCC30); then 0x1DC1EC sb 0x0E -> byte [slot1+0xB] (slot1=0x771BCC, +8 word top byte = status 0x0E "pending")
 289.2M..295.2M+ 0x1DCF8C sw t6,8(s1) (func 1DCEE0) called from handler 0x438EA8 in INTERRUPT context (sp 0x81ef0, stack 0x81fc0): low 25 bits of slot1+8 accumulate progress
   (0x0E000000 -> 0x0E021800 ...); handler 0x438EA8 = SIF command-packet callback: reads packet from buffer [0x76A518]=0x2076A440, copies, calls 435ED0, dispatches (cmd id bit31 etc).
 Job done <=> word<0 (bit31 set by a later packet; not captured). => IOP->EE SIF packets drive job1 progress+completion ~74M cycles (~0.25 s) after submit.
 Slot1+8 was never written before 215.5M. pcsx2 [ctx+0xC]=1 at 215.5M matches recomp's cbfc0C=1.

## 7 CID1 requests batched in one sceSifSendCmd (4th reference boot; cond bp 0x438E28 [guest sceSifSendCmd] a0==1 && [a3+4]==7; 2026-10-23)
sceSifSendCmd(a0=cid, a1=pkt, a2=psize, a3=srcExtra, t0=destExtra(IOP ring), t1=sizeExtra); ra=0x1DD0C4. Request = 0x20 bytes: {size=0x20, op=7, slotPtr, seq, fd, dst, reqSize, flags}.
 hit1 @215.53M cyc: a3=0xA15220: req seq 0x6E slot 0x771BBC fd=0 dst=0x177B00 size=0x10000 flags=1 ; IMMEDIATELY FOLLOWED in the same buffer by
                    req seq 0x6F slot 0x771BCC fd=0 dst=0x018A7E00 size=0x21800 flags=0   (== job1; 0x21800 = progress seen later)
 hit2 @323.78M cyc: a3=0xA15260, t1(sizeExtra)=0x40 = TWO requests: seq 0x70 slot 0x771BBC dst 0x177B00 size 0x4000 flags 1 ; seq 0x71 slot 0x771BCC ...
So one sceSifSendCmd carries N packed 0x20-byte requests (sizeExtra = N*0x20). Each gets its own completion (reply packet -> guest cb 0x1DCEE0).
Note: pcsx2 Open/Seek requests use fd=0 in the request; recomp Open returns fd=3 and logs fd=3 in raw_req (internal base 3) - equivalent, not the bug.

## 8 Sound-driver shared memory (5th reference run, resumed from the SCEA/pre-SCEA screens; F reaches state 9 during the DOLBY FMV, ~1B cycles after resume)
Layout [INFERRED from 3FBCE8/3FBE78]: command ring at 0x747080 (1024 x 16-byte {cmd,a1,a2,a3}, index gp-0x7A4C), enqueued by 3FBCE8(cmd,a1,a2,a3); status/shadow area at 0x74B080 (= ring end).
 Voice table word v = [0x74B140 + 4*v] (read by 3FBE78 via 402888, used by 3F7780). Values are LIVE (time varying), seen: t_a [0x74B140]=0x8000 [0x74B144]=0x8000 ; t_b [0x74B140]=0 [0x74B144]=0xC000 (F already in state 9 both times).
 Also [0x74B080]=[0x74B084]=0x7FFF. State 8->9 needs 3F7780(obj,0) >= [s0+0x84]=0x4000 at some poll.
 A CPU watchpoint (onchange) on 0x74B140 NEVER fired although the word changed => written by IOP->EE DMA (SIF), not by EE stores.

## 9 Voice table vs time in state 8 (6th reference run, cond bp 0x3FBE78 [0x772188]==8)
 313.9287M cyc: state 8 first poll (voice0 a0=0, then voice1 +101 cyc): [0x74B140]=[0x74B144]=0.
 323.77M cyc (+9.84M ~ 2 frames): [0x74B140]=[0x74B144]=0x4000 (== [s0+0x84]) -> 8->9. Later samples 0x8000, 0xC000 (steps of 0x4000 = stream chunk size; requests seq 0x70 size 0x4000).
 => voice word v = IOP-reported progress of the streamed-audio voice in 0x4000 chunks (INFERRED: SPU transfer/play position). Voices 0 and 1 (mask 3, stereo pair).
SG2 audio RPC path (docs/SG2_SPEC.md): sid 0x11223344 client 0x74B240, send ring 0x747080 (N*16B {op,a1,a2,a3}, N=[0x72C624]), recv 0x74B080 (0x1C0 B) = IOP status block (IOP buf 0x8D38). Called each frame from 3FBFB0 (ra 0x3F6360).
 Recomp HLE (RPC.cpp ~441-560, SG2_AUDIO) zeroes the recv buffer on every call => table stays 0 forever. Sample ring prefix at a late call: ops 0x13(a1=0x187b00,a2=0x25010,a3=0x23b0), 0x10, 0x0f, 0x0e(a2=a3=0x1e3c), 0x0d, 0x0b(a1=1,a2=0x1dffff).

## 10 SG2 audio RPC calls at dolby FMV start (7th reference run; cond bp 0x439A28 [guest sceSifCallRpc] a0==0x74B240 && t0!=0 && [0x772188]>=5; send=0x747080 N=t0/16)
 call A @196.2M cyc, F state 5, N=2: {0x18, 0x0002401B, 0x58800100, 0x00177B00} {0x18, 0x0102401B, 0x98800100, 0x00177F00}   (op 0x18 "Transfer Waveform": a3 = EE source 0x177B00/0x177F00 = movie audio chunk read by CID1 job0 dst 0x177B00)
 call B @304.45M cyc, F state 8, N=7 (stream start, 2 voices mask 3): {0x1C,3,0,0} {0x1A,1,0,0x3FFF0000} {0x1A,2,0,0x00003FFF} {0x1B,3,0,0xBB80} {0x1B,3,0,0xBB80} {0x1A,1,0,0x2C800000} {0x1A,2,0,0x00002C80}  (0xBB80=48000 Hz)
 call C @1.66B cyc, state 9, N=2: {0x18,...,0x177B00} {0x18,...,0x177F00} then op 0x19 a1=1 queued (next chunk refill / stop).
 Status words after call B: voice table [0x74B140+4v]: 0 -> 0x4000 within ~2 frames; later 0x8000 / 0xC000 / 0 (wrap) with voice0 and voice1 at different values.
 MODEL [INFERRED, fits all samples]: ring buffer of 0x10000 bytes per voice in SPU RAM, 0x4000 chunks; status[v] = END of the chunk currently being played = (((pos>>14)+1)<<14) & 0xFFFF;
 pos advances at real-time ADPCM rate = 48000*16/28 = 27428 B/s per voice (pitch 1.0) from key-on (op 0x1C a1=mask). => first poll after key-on = 0x4000 = [s0+0x84] => state 8->9 immediately.
 The game refills a chunk (CID1 Seek size 0x4000) each time the reported end-offset changes.

## 11 sceMpegGetPictureRAW8 reference (8th run; bp 0x31A2B8 / 0x31A2C0 around `jal 319F14` in 31A240)
Call: 319F14(a0=0x772310 [sceMpeg ctx], a1=dst 0x163A280, a2=0x300 (MB capacity), a3=([s1+0x1FC]==1) =1 -> j 408DB8 [= RAW8 impl: sets inner=[a0+0x40]: [+F8]=a2 [+EC]=(a1&0x0FFFFFFF)|0x20000000 [+F0]=[+F4]=[+C4]=0, jal 4084D0 decode loop (IPU)]).
 Returns v0=1 after ~1 frame (synchronous); first frame output is black: per MB Y=0x00 x256, Cb=Cr=0x80 x128. Later frames carry real data (Y 0x0F..0xFF, TV-range black ~0x10; chroma ~0x80).
 sceMpeg ctx during playback: [a0+0]=0x200 (width 512) [a0+4]=0x140 (height 320) [a0+8]=frame counter (0xE2=226 at sample) [a0+0x20]=0xDB; at first call all 0 and [+0x10..]=-1.
 OUTPUT LAYOUT (verified by edge continuity, MB k and k+1 vertically adjacent: diff ~7 vs ~170 horizontally): macroblocks are COLUMN-MAJOR (mb index = mbx*MBrows + mby); each MB = 384 bytes:
   Y 16x16 raster (256) | Cb 8x8 raster (64) | Cr 8x8 raster (64). Picture grid = 32 x 20 MBs (512x320) = 640 MBs (a2=768 is buffer capacity, 32x24).
 Triple buffer ids in [s1+0x1D8..]=0x96,0x97,0x98 (buffers at 0x163A280 + k*0x48000 observed).

## 12 Movie loop timing / end condition (9th run)
 31A240 per F frame: call1 a1=0 [s1+0x1F0]=0 [s1+0x1F4]=0 [s1+0x1F8]=0; call2 (next F frame) a1=2 [+1F0]=1 [+1F4]=1 [+1F8]=2 (time advances +2/frame; decode when a1 >= [s1+0x1F8]).
 0x57F2DC (vtbl[3] of list node 0x741918, called from 24C680): first call inits (24BB00(0x772180), flag [0x72D390]=1, [s0+0x1FC]=0, [s0+0x188]=0, 428B80(cb 0x31A3C8)), then tail-calls 31A240(0x772180, a1=time).
 F state 9 path end 24C5A0 (slt t7,t5,t7 ; t5=[s0+0x64] t7=[s0+0x5C]): frame1: t5=4 t7=0xFB(251) => continue; else state=10 (24C5AC). ctx at that time: [+58]=0x17800 [+5C]=0xFB [+60]=4 [+64]=4 [+68]=0x4000 [+6C]=0 [+70]=4 [+4C]=0x018B7200 [+48]=0x018A7E20.

## 13 F state-9 frame-1 control flow (10th run; bp 24C4F8/24C5A0/24C5E8)
 PCSX2 frame1: 24C4F8 ([s0+4C]=0x018A7E30) -> 24C5A0 ([+60]=[+64]=2, [+4C]=0x018B7200) -> NO 24C5E8 -> next frame 24C4F8 (so 24C5A0 exits via 24C5B8..24C5C8 bnez t6 -> 24C4B0 [jal 3F7E38] -> 24C2BC exit).
 24C5C8 test: t6 = [s0+0x6C] + [[s0+0x48]] ; t6 = slt(t5=[s0+0x64], t6) ; bnez -> 24C4B0.   PCSX2 [s0+0x48]=0x018A7E20 -> [0x018A7E20]=0x12 (frame/size field), [+4]=8.
 24C5D0 path (clears [s0+4C], pump 3F7E38, expects refill [s0+4C]!=0) is the *other* branch (taken when t5 >= t6).

## 14 Writers of F ctx [+0x48] (0x7721C8) and [+0x58] (0x7721D8) (11th run, onchange watchpoints)
 ctor 0x24BCF0 (func 24BC48 via 319F38) zeroes [+0x48]/[+0x4C]; F 0x24C25C sw t7,0x58(s0)=0x21800 (hdr+0x18, 195.84M cyc);
 REAL SETUP: @304.0754M cyc [+0x48]=0x018A7E20 written by 0x24C900 and [+0x58] by 0x24C914 (t5; later 0x17800) inside func 24C8B4, called from 24C7DC (jal at 24C87C... chain),
 which is called by the command dispatcher cmd-8 case at 0x24CDFC (`jal 24C7DC` a0=s1 ctx, a1=s3) when: 24CBFC==0, [s1+8]!=8 (state was 6), and [s1+0x64]<=0 (blez at 24CDD4; pcsx2 [+0x64]=0 [+0x60]=0 [+0x68]=0x10000 [+0x6C]=0).
 24C7DC itself: init flag [0x72C7A0], jal 24CBFC again (bnez -> exit), releases slots [s0+0x10],[s0+0xC] (1DB6A4/1DB798, sets -1), then 24C8B4 sets the stream buffers.
 Order in pcsx2: cmd 8 executes while F state == 6 (304.07M), then cmd 16 -> state 7 (304.09M) -> 24CB38 -> state 8 -> 9.
 Dispatcher cmd 8 case when [s1+8]==8 returns -2 forever (24CDCC b 24CD80): so cmd 8 MUST run before state 8.

## 15 Chunk magic check in 24C8B4 (12th run; bp 0x24C8E4)
 24C8B4: t4=[s0+0x34+4*[s0+0x50]] (=0x018A7E00 in pcsx2) -> [s0+4C]; lq 16 bytes at t4 compared (MMI lq/pceqw/ppach/nor/sltiu) with 16-byte constant at ELF 0x6EAFF0 = "GroupOfDataInfo\0" (47726f75704f6644617461496e666f00); equal -> [+48]=t4+0x20 (24C900), [+6C]=[t4+0x10], [+58]=[t4+0x28]... ; else branch 24CA2C (error).
 pcsx2 buffers after the CID1 Seeks: 0x018A7E00 (job1, 0x21800 B): "GroupOfDataInfo\0" 00000000 10000000 ... 12000000 08000000 00780100 ... "Mpeg2Video\0.." (data directory).
   0x00177B00 (job0, 0x10000 B, dst differs in recomp = 0x18D000): head <bytes removed> (looks like MIPS-like/ADPCM-ish binary).
   F header @0xD15B00: <bytes removed>.

## 16 Movie file layout vs CID1 Seek positions (recomp probe_ap scan of new_dolby_pl2.str, size 1968128 = 0x1E0800)
 "GroupOfDataInfo\0" at file offsets 0x10800, 0x36000, 0x51800, 0x75800, 0x96800. Header (2048 B = 0x800) at offset 0 ('str', frames 251).
 pcsx2 stream reads (sizes 0x10000, 0x21800, 0x4000, ...) are sequential from file offset 0x800: 0x800..0x10800 (job0), 0x10800..0x32000 (job1, starts "GroupOfDataInfo"), 0x32000..0x36000 (seq 0x70, next group at 0x36000 exactly).
 Recomp started at offset 0 => job1 got file[0x10000..] (no magic) => 24C8F4 compare fails (t7_cmp=0) => [+0x48]/[+0x58] never set.

## 17 SG2 op 0x18 (waveform transfer) packet format (10th run; bp 0x3FBCE8 a0==0x18, caller 0x402658 packs a struct at a0)
 Call A args: a1=0x0002401B a2=0x58800100 a3=0x00177B00 (t7=0x4000 size field, t6=0x100, t5=0x1B). Packing (from 0x402658-0x4026BC, S=struct ptr):
  a1 = (byte S[0]<<24) | (S[4]&0xFF0000) | (S[0x14]&0xFF00) | ((S[0x10]&0xFF0000)>>16)
  a2 = (S[0x10]<<16) | ((S[0xC]>>8)&0xFFFF)
  a3 = (S[0xC]<<24) | (S[8]&0xFFFFFF)   -> S[8]=EE source addr (0x177B00 / 0x177F00); size/SPU-dest fields not yet decoded.
 Stream header (movie hdr words): 48000 Hz (0xBB80), interleave fields 0x400/0x4000/0x10000. Movie audio = SPU-ADPCM, 2 voices (L=mask1,R=mask2), vol 0x3FFF, key-on op 0x1C mask 3.
 Recomp already receives the same ops 0x18/0x1A/0x1B/0x1C (probe_aq.log) but SG2 HLE only fakes status; no ADPCM decode/output (ps2_audio.cpp backend exists: onVagTransferFromBuffer, play(sampleAddr,pitch,vol,voice)).

## 18 Movie bitstream feed (11th run; bp 0x319E0C hit, backtrace 319E0C <- 408FE0 <- 40FC48/40FEB0/412148 <- 4084D0 <- 408DB8 [RAW8] <- 31A240 <- 24C2DC)
 319E0C = Nodata callback (sceMpegAddCallback type 1) called FROM INSIDE RAW8's decode loop. It pops {addr,size} from a guest ring (entries 0x696D88+8*idx, 32 entries, write idx [0x696E88], read idx [0x696E8C]); empty -> feeds dummy 0x696D40 (00 00 01 B7); else sets [0x696D54]=addr [0x696D58]=size and programs IPU_TO DMA4 (0x1000B410 MADR, 0x1000B420 QWC=(size+15)>>4, 0x1000B400 CHCR=0x101).
 First call: head=0 tail=8; entries {18A7E50,1154} {18A8FD0,7BA8} {18B0BA0,1490} {18B2050,51A8} {18B7220,547C} {18BC6C0,1700} {18BDDE0,59C8} {18C37D0,5D08}. Entry0 = MPEG-2 ES `00 00 01 B3 20 01 80 14 ...` (seq hdr 512x320). Group header at [0x18A7E20]: 12 00.. 08 00.. 00 78 01 00 | "Mpeg2Video" | +0x24 size 0x1154.
 Recomp: guest never calls sceMpegDemuxPss/AddBs; HLE RAW8 never feeds the decoder -> have=0 forever (probe_ay: 6 calls, all black). Perf (probe_ay): per movie frame ~1100 MSCALs x ~0.8 ms in VU1 interpreter = ~0.85 s/frame; memcard screen: GIF/raster ~890 ms/s.

## 19 Movie VU1 colour conversion (from recomp dumps logs\vu1dump, 2026-10-24; NOT a PCSX2 observation, but the guest program/data are identical)
 VU1 program start PC 0x048 (code sig FNV1a64[0:0xE00]=0xF72A6639E95D7AC8) per 16x16 MB: 16 GIF packets x 16 POINTs (PACKED RGBAQ,XYZ2, PRIM 0x200 -> context 2), target FRAME_2 FBP 0x150 FBW 8 CT32, 512x384. MB order column-major (mbx=k/24, mby=k%24). VU memory: qw 0x60+p (p 0..255): x=Y[p] raster, y lane = Cb[p] (p<64, via UNPACK S-8 masked lanes), z lane = Cr[p] (p<64), w=Y; same Y/Cb/Cr bytes as guest RAW8 MB (idx*384: Y|Cb@+0x100|Cr@+0x140).
 Output colour ~ JFIF full range: R=Y+1.402(Cr-128) G=Y-0.344136(Cb-128)-0.714136(Cr-128) B=Y+1.772(Cb-128), clamp; mean abs error vs dumped points 0.5-2 (nearest chroma (py/2)*8+px/2); max ~15-20 => the real program likely interpolates chroma slightly or uses fixed-point coefficients.

## 20 Movie shutdown 0x24BFF8 at the natural end of the dolby movie (12th run; bp 0x24BFF8, a0=0x772180)
 Entry state: ctx[+8]=0x0A (state 10), [+0xC]=0xFFFFFFFF, [+0x10]=0x00000000 (handle 0), [+0x14]=0, [+0x18]=0xFFFFFFFF. CID1 device 0x771B88: dev30 [0x771BB8]=1; slot0 (0x771BBC) allocated: words 'DFCF',0x8B,0x8E000000.. (completed, bit31 of word2 set); slots 1..15 empty. So at the natural end exactly ONE job slot (handle 0) is allocated, no reads in flight; 0x24BFF8 polls+releases it (1DA880 a2=1, 1DB798), then Close(op4) allocates its own slot (dev30=1 at the Close send, seen with bp 0x438E28 a0==1 && [a3+4]==4).
 Recomp (probe_bm): dev30_before=3 at the Close, dev30 stays 2 after => 2 extra slots (max dev30 reached 4 in recomp during movie 1; the game keeps >2 reads in flight when playback is slow/early-ended) that 0x24BFF8 does not track ([s0+0xC],[s0+0x10] hold only 2 handles).

## 21 CID1 device job slots in steady state (advertise movie, F state 9; PCSX2 13th run, paused mid-play)
 ctx[+0xC]/[+0x10] handles; dev30 [0x771BB8]=2; slot0 (0x771BBC) 'DFCF', seq 0xD7, word2 0x8E004000, word3 0x4000; slot1 (0x771BCC) 'DFCF', seq 0xD8, word2 0x8E022000, word3 0x22000; slots 2..15 empty. bp 0x1DC67C (alloc+submit method) never hits in 10 s of playback => reads RE-ARM slots 0/1; release (1DBAA0) only via shutdown 24BFF8. 1DA880(dev=0x771798,h,a2,a3)=generic wait/poll -> device vtable[1] = 1DC650 -> 1DC578 (poll via 1DD010 which does a sceSifSendCmd(0x10?) pump). 1DC67C(dev,&handleOut,a2,a3,t0)=alloc slot (1DBA64) + submit (1DBB00). Movie file here: debug/us/movie/new_advertise.str (2nd movie after dolby; header frames 0x1845=6213).

## 22 CID1 slot alloc/release sequence at the START of the dolby movie (PCSX2 14th run; bp 0x1DBA64 alloc and 0x1DBAA0 release, cond [0x772188]!=0)
 #1 alloc (dev30 0->1, F state 1, ctx[+0xC]=[+0x10]=[+0x14]=-1): chain 1DBA64 <- 1DC7BC <- 1DAC20 <- 1DACF8 <- 24BC48 (movie Open) <- 319F38 <- 4E2730 (Open job -> slot 0, handle stored in ctx[+0xC]).
 #2 release slot 0 (a1=0): 1DBAA0 <- 1DCEC4 <- 1DB798 <- F state-1 handler at 0x24C218 (code 24C1DC: poll 1DA880(h=[s0+0xC]) ==1, 1DB6A4 get result, 1DB798 release, [s0+0xC]=-1, then magic check "str" at [s0+0x1C], 24BDC8 header parse).
 #3 alloc: 1DBA64 <- 1DC968 <- 1DAF20 <- 1DB074 <- 0x24C2DC (state-1/5 block: first stream read submit, with the F ctx now holding the header fields [+0x48],[+0x58]..).
 #4 release a1=0 from 0x24C46C (inside the 0x24C2DC block).
 #5 alloc: 1DBA64 <- 1DCC30 <- 1DB3E4 (other submit type).
 Steady state afterwards = slots 0/1 re-armed (golden sec.21). i.e. the Open slot MUST be released at 0x24C218 (and the next at 0x24C46C) so the stream jobs land in slots 0/1 again.

## 23 sceMpeg ctx 0x772310 during dolby (PCSX2, 2026-10-25)
 [+0]=512 [+4]=384 (0x180) [+8]=0x74 frame ctr; [+0x70..]: 512, 384, 0x300 at 0x772380/84/88 (fixed config). Stream header dolby = 512x384, advertise = 512x320. RAW8 a2=768 always. CORRECTS sec 11 note "(+4)=0x140": dolby height is 384.
 Stream reads (op 7 video, bp 0x24CB10): +0x58 vsize 118784 @ +0x60=36 (+0x50=1,+0x74=3); 104448 @ 54 (+0x50=2,+0x74=4). 0x24CA3C a1=IOP ring addr (+0x4000 per call), a2=0x4000.

## 24 Movie init 0x319F38 (PCSX2, 2026-10-25)
 319F38(a0=0x772180,a1,a2=w,a3=h,t0=flag) from 0x4E2B4C: dolby h=0x180; intro (512,0x140,t0=0) ra=0x4E2B50. Stores [a0+0x204]=w [+0x208]=h [+0x20C]=(w/16)*(h/16) (RAW8 a2), [+0x210]=flag byte. w/h read from a per-scene table entry ([table+[scene+0x110]*stride]+4/+8/+0xC). Watchpoint hit on [0x772388] writes at 0x319F8C (ra 0x319F84) with s2=height.

## 25 Intro stream group boundary order (PCSX2, intro frames 628-646)
 bp 0x24CB10 @frame 628 (+0x58=139264,+0x50=1); pump 0x24C7DC entry @frame 646 (+0x58 still 139264, cycles 676574826); then 0x24CA3C (ring, a2=0x4000, +0x58=92160 already NEW, cycle +1400) then 0x24CB10 (+0x58=92160, +2800). New +0x58 is set by the pump before the reads. Expression syntax in the PCSX2 MCP: [0xADDR] reads a word; conditional bps accepted (a2 != 0x300).
 ctx at frame 604: [+0x5C]=0x1845 (6213) [+0x60]=[+0x64]=0x25C [+0x74]=0x22 (group 34) ; intro table entry flag t0=0.

## 26 Lag behaviour of the real game (user test, PCSX2 EE cycle rate 50%, ~15 fps)
 FMVs smudge, flicker black for a few frames, block tearing at the top/bottom borders ("sharp teeth"), recover, never end early. Visual artefacts under lag are native.

## 27 Group descriptor + F loop (PCSX2, intro, idx60=100, g74=15; 2026-10-26)
ctx 0x772180: [+0x48]=0x181B620 (= video buffer 0x181B600 + 0x20) -> {w0=18 (frames in group), w1=4 (sub-chunks), w2=0x1B800}; [+0x4C]=0x181B630 (first sub-chunk) with [+0x10]=0x100 (ready idx), [+0x14]=0x7F38 (size); [+0x50]=1; [+0x70]=0.
F loop 0x24C544..0x24C714: iterates [+0x70] over w1=4 sub-chunks, [+0x4C] += ((size+0xF)>>4<<4)+0x20 per chunk. Real tick = 2 vblanks (9.84M EE cycles; EE 294.9 MHz, vblank 4.92M cycles); decode 0x408E90 runs once per tick; 0x31A240 gate a1>=[obj+0x1F8] with a1==[+0x1F8] each call (+2/tick).
Chunk ring read per group: audio 16 KB (cmd1 flags=1) then video (cmd1 flags=0); ring chunk = 18 vblanks (88.6M cycles).

## 28 SG2 at title (post-intro state, cond bp 0x439A28 a0==0x74B240 && t0>0x20; ra 0x3FC06C)
 Steady state (silent/idle and during title): every vblank one call, N=2: {0x1A,1,0,0x2C800000} {0x1A,2,0,0x00002C80} (volumes only).
 First call with N>2, ~1.5 s (428M cyc) after resume from post-intro pause: N=7 {0x1C,3,0,0} {0x1A,1,0,0x3FFF0000} {0x1A,2,0,0x00003FFF} {0x1B,3,0,0xBB80} {0x1B,3,0,0xBB80} {0x1A,1,0,0x2C800000} {0x1A,2,0,0x00002C80}
 == identical to movie stream-start (section 10 call B). Title music = same 2-voice (mask 3) 48 kHz streamed ADPCM path. The 0x18 waveform transfers precede it (N=2 calls, not yet captured).
 CORRECTION to section 17: op 0x18 a3 low 24 bits (0x177B00/0x177F00) is an IOP RAM address, NOT EE. EE 0x177B00 holds MIPS code (jr ra / addiu sp epilogues) both at title and movie. Audio bytes live in IOP RAM, filled by CID1 (CD stream) reads. IOP RAM not readable via the MCP (0x1C177B00, 0xBC177B00, 0x1F4177B00 all read zero).
 Title music start sequence (post-intro state, deterministic cycle counts): call @2741.99M cyc N=2 {0x18,0x0002401B,0x58800100,0x00177B00} {0x18,0x0102401B,0x98800100,0x00177F00} (identical to movie call A); then N=7 stream-start @2756.75M cyc (see above). Intro teardown ring (stale, N=0): {0x1D,3} {0x19,0} {0x19,1}.
 Packing decode of op 0x18 [INFERRED]: S[8]=IOP src 0x177B00; S[0xC]~0x10000 (total bytes); S[0x10]=0x1B5880 (low16 0x5880 = SPU2 dest addr, 0x9880 for voice 2); S[0x14]&0xFF00=0x4000 (chunk); S[0]=0/1 (core/voice).
 PCSX2 MCP condition syntax: use [addr] for memory deref; *(u32*)/lw() are invalid and silently make the bp fire every time.

## 29 VIF1 block-fill packet with CYCLE.CL=0 (title, pcsx2 EE 0xA80AD0..0xA80B28; 20 copies at 0xA7C368, 0xA80B08...)
 words: 01005000 (STCYCL cl=0 wl=0x50) 30000000 (STROW) +4 words ROW=(<bytes removed>) 20000000 (STMASK) 55555555 (all fields=row) 7C50003C (UNPACK V4-32 num=0x50 addr 0x3C) 7C500121 (UNPACK num=0x50 addr 0x121) 01000101 (STCYCL 1,1).
 Both UNPACKs carry NO data: with CL=0 the VIF consumes 0 source qw and writes ROW into 80 qw each.

## 30 VIF1 DMA kick + VU1 packet tables (character-select state, pcsx2 cycles ~243.5M)
 sceDmaSend = guest 0x412FE0 (a0=channel 0x10009000 for VIF1, a1=tag address): sets TADR (+0x30) = phys(a1), QWC=0, CHCR |= 0x105. Caller ra 0x3B3AE4 (wrapper 0x3B3A90, called from 0x103940). cond bp `a0 == 0x10009000`.
 First chain seen: head 0xBBAB00 = tags {0x10000002 (cnt qwc2) FLUSH DIRECT2} + GS reg packets (A+D) - small GS-register packets chained (title/UI).
 VU1 "MSCAL 1" (word 0x14000001, program start byte 0x08) packet table in static RAM: 0x720DFC + n*0x30 (>=16 entries). Each entry holds the VU1 data header qw {0x190, 0x3FB, 0x3FA, 0} (same shape as the recomp title capped-run header) + UNPACK 0x64018002 words. => UI/2D batches go through program 0x08; 3D models use other start PCs (not yet found).
 pcsx2 VU1 memory (0x11008000) is not readable through the MCP, so VU1 input/output cannot be compared directly; compare EE-side packet data (RDRAM) instead.

## s31 per-model matrix block producer (PCSX2, paused at title)
- VIF1 packet (static, RDRAM 0xA15580 / 0xA90900): REF tag `0a000030 <addr>` qwc=10 then VIFcode 0x6C0A8006 (UNPACK V4-32 num=10 dest=6+TOPS) => the 10-qw block is at RDRAM <addr> (e.g. 0x00B72DC0, 0x00B67CD0).
- Write watchpoint on 0xB72DC0 (and 0xB67CD0) hit at PC 0x003BD6C0 = `sqc2 vf08,(a0)` inside matmul function 0x3BD680..0x3BD6D4 (guest file sub_003BD690_0x3bd690.cpp case 0x3bd690): lqc2 vf4-7 <- (a1) ; lqc2 vf8-11 <- (a2) ; `vcallms 0` (VU0 microprogram at 0) ; sqc2 vf8-11 -> (a0). ra=0x3BB51C. Seen: a0=0xB72DC0 a1=0xB72E60 a2=0xB72E00.
- Sane example inputs: a1 (4x4) = diag(430.02, 401.33, -524185) rows {43D702FB,0,0,0},{0,43C8AAD2,0,0},{0,0,C8FFC3D3,0},{44FFF17E,44FFF180,48FFE3D1,3F800000} (viewport/projection). a2 = rotation/scale {3F83BB57,0,0,0},{B7867255,BFA2D70B,3E169268,3E16911F},{38E21B6B,BE41887F,BF7D39D6,BF7D37AF},{400BE8E6,4243DF0C,4352D70D,43530874}.
- Output (vf8-11 before store, all finite): {43DD47BE,0,0,0},{439687B6,C3518172,420C4800,3E16911F},{C4FD27D9,C5035249,C36BF000,BF7D37AF},{48D605D6,48DF3E89,48181000,43559CD2}. Recomp bad instances show lanes x,y = +-FLT_MAX in this block.
- Regs at hit: vf12={0,-1,0,0} vf13={0,0,0,1} vf14={3FD8979F,C15F8AF2,3ED8BCD6,3ED8BAFB} vf15={C3C28AB7,C28F6E72,C325BAFD,C3258663}. VU0 micro memory not readable via MCP.

## s32 camera/view matrix object (PCSX2, paused at title)
- matmul 0x3BD690 call from 0x3BB334 (ra=0x3BB340): a0=fp+0x1A0, a1=s0, a2=s7=0x00785B30 = persistent camera/view matrix (4x4, 64 B): rows {3F800000,0,0,0},{0,BF7D37AF,3E16911F,0},{0,BE16911F,BF7D37AF,0},{4008F1AF,4219B010,43559CD2,3F800000} (rotation about X + translation). Same data duplicated at 0x785B70 (copy) .
- Write watchpoint on 0x785B30 hit at PC 0x2542B4 = `sq t3,0x40(t7)` in function 0x254280 (t7=0x785AF0 object): copies qw 0x80..0xB0 of the object over qw 0x40..0x70 (then calls 0x3BAF98 matrix builder -> a2 = t7+0x40). Backtrace: 0x254280 <- 0x15B750 <- 0x1037E8 <- 0x100114.

## s33 camera matrix producer chain (PCSX2)
- Write watchpoint 0x785B70 (camera matrix copy) hit at PC 0x4060C0 (`sq t0,(a0)`) inside 0x406068 = libvu0 sceVu0InversMatrix (rigid inverse: transpose 3x3, trans = -(R^T t)), called from lookAt-like builder 0x406558 (ra 0x4065E8) <- 0x359EFC <- 0x2540E4 (camera update) <- 0x233E4C <- 0x25B3B0. a0=0x785B70.
- Builder 0x406558 calls: 0x406248 sceVu0UnitMatrix, 0x405F98 (vec op, recompiled), 0x405FE0 sceVu0Normalize (HLE in recomp), 0x4061A0 sceVu0TransMatrix, 0x406068 InversMatrix (HLE), 0x406020 TransposeMatrix (HLE), 0x405F50 MulMatrix (HLE). Many camera math fns are HLE stubs (Kernel/Stubs/VU.cpp).
- REAL sceVu0Normalize (0x405FE0, VU0 macro): len=sqrt(x*x+y*y+z*z) (XYZ ONLY); Q=1/len (div by 0 -> +-FLT_MAX); out.xyz = src.xyz*Q; out.w = 0. Recomp HLE (VU.cpp:728) includes w in len and writes out.w = src.w*invLen => DIVERGES (w nonzero, len wrong when w != 0).
- Camera constants (RDRAM 0x7213E8..): 42800000(64.0) 457BFF00(4031.9) 3D800000(.0625) 3F000000(.5) 3E800000(.25) 38D1B717(1e-4) 40000000 3F800000 BF800000.

## s34 up-vector at camera update (0x2540E4)
- Caller 0x169144..0x169168: up built via VU0 macro (vsub.xzw/vaddw.y/vsub/qmfc2). PCSX2 at 0x2540E4 entry: a3 words {0,BF800000,0,0}; vf0={0,0,0,3F800000}; s7 later = same; f22(roll)=0, f23=1.0.
- PCSX2 at 0x254150: v0=a0=0x785B70, camera matrix rows sane.
## s35 EE FPU (ex fpu run, ours): 1/0=7FFFFFFF (PS2: 7F7FFFFF), -1/0=FFFFFFFF (FF7FFFFF), 1e30*1e30=7FFFFFFF (7F7FFFFF), cvt.w.s(1e20)=80000000 (7FFFFFFF), cvt.w.s(NaN)=80000000 (7FFFFFFF). sqrt(-1)=1.0 OK.

## s36 node-draw loop (title, PCSX2)
- Loop sub_002805B8 0x280814..0x280958 over node vector (s4=34/batch); gate 0x268714 hit every ~6-8k cycles. Cull call 0x26C9B8 returns v0=1 in 4/4 sampled hits (pc 0x28087C). Draw fn 0x26831C ra=0x28092C a0=node a1=renderer 0xCEAD50.
- Ours (log ga): all 34 nodes pass mask/flag (and=FFFF.., b30=1,b35=1) but gate reached only ~1.5x/frame.

## EE busy share at the title menu (2026-10-29, pause-sampling, 25 samples)
- 3/25 at 0x435FB0: vsync wait = busy-poll of INTC_STAT (0x1000F000) bit 2 in func 0x435F70 (called from 0x404198).
- 8/25 in 0x3ABA20-0x3AEF78 (float compare loop at 0x3AC0F0-0x3AC150: lhu index, lwc1, c.le.s; a sort/sift), rest spread
  (0x239D20, 0x23CC40, 0x2422D8, 0x244F14, 0x3B8098, 0x3C1F00, 0x441F68, 0x4FCC20).
- => real EE is ~85-90% busy per frame at the menu (coarse; pause lands on block boundaries). Backtrace tool returned stale frames.

## 29 Movie stream start: refill vs read issue vs read latency (PCSX2, 2026-11-15, dolby + intro)
 3F7BA8 refill (obj 0x1900E00) uses voice-0 pos only; enqueues cmd1 (a3=consumed=0x4000) on every pos step. Stream start: pos 0->0x4000 then 0x4000->0x8000 only ~3.3 vblanks later (dolby 904.32M/920.31M cyc; intro 2370.51M/2386.83M), then ~18 vblanks per step. L/R pos also skew in the real game (0xC000/0x8000 seen).
 Read issue 0x24CA3C: intro E1 read issued 487 cyc after E1 (frame 0); E2 (frame 2, dev30=2) read deferred to the frame-0x12 group boundary (2462.21M, dev30=0 at issue); dolby same (999M at frame 0x12, 1089M at 0x24). Exactly ONE audio+video pair per boundary; backlog drains one per group.
 CID1 slot while in flight: word2=0x0E000000 word3=0 (slots 0x771BBC/0x771BCC); done: word2=0x8E00<size> word3=<size> (audio 0x4000, video 0x1800). Pair issued 2462.21M, first poll (1DA880 from 0x24CC54) seeing done = 2472.05M = next F tick (~2 vblanks). Recomp HLE sets the done bit synchronously inside the request (RPC.cpp ~2470-2481).

## 30 Dolby movie end-of-stream (PCSX2, 2026-11-16, total 0xFB)
Read pair = audio read at 24CA3C (a2=0x4000) then video read at 24CB10; [ctx+0x58]=video size, +0x74=group.
| frame | +0x6C | group | video size | notes |
| 0xA6 | 0xA2 | 0xA | 0x1D800 | pair; dev30 1 during video issue |
| 0xB4 | 0xB4 | 0xB | 0x24800 | pair; refill (3F7C28) right after, a3=0x4000, s3=-0x18000, [+0x248]=0x3C000, [+0x244]=0x58000 |
| 0xC4 | - | - | - | refill only |
| 0xC6 | 0xC5 | 0xC | 0x17000 | pair |
| 0xD6 | - | - | - | refill only |
| 0xD8 | 0xD7 | 0xD | 0x800 | pair (tiny last video chunk) |
| 0xE8 | - | - | - | refill only |
| 0xEA | 0xE9 | 0xE | 0 | AUDIO ONLY (no 24CB10 hit); slot done 0x8E000000 = 0-byte reply |
| 0xFA | - | - | - | refill; state still 9, movie plays to the end |
Every [+0x58] value differs per group (never reused). One pair per group, about 18 frames apart, to the end.

## 31 Movie frame clock (PCSX2, 2026-11-16, intro)
- Movie update 24C164(ctx, step) is called from wrapper 24CE28(step) <- 4E2DF8. step = [0x696FD8] delta (31A514 returns [0x696FD8], latched from [0x696FD0] = game vblank count). Intro: step=2 (30 Hz loop).
- 24C4D4 (state 9): audio pos = 3F7780(stream, voice 0) compared with [ctx+0x84]; 24C52C-24C558 gates the frame advance against [[ctx+0x4C]+0x10]. Frame = f([ctx+0x60] += step) via 24B840 when [0x635480]==1.
- Read pairs (24CA3C) are issued from the SG2 stream callback dispatcher 24CD04 (event switch at 0x6EB008), i.e. driven by AUDIO consumption, not by video frames.

## 32 SG2 stream event queue drives movie reads (PCSX2, 2026-11-16, dolby start)
- Stream obj 0x1900E00 has a 32-entry FIFO: head [+0x228], tail [+0x22C], entry i at +0xA8+12*i = {event, a2, a3}.
- Push 3F7850(obj, ev, a2, a3): append; if ev==1 and ([obj+8] & 8) also append ev 8 (a2=a3=0). Refill 3F7BA8 pushes ev 1 at 3F7C28, so every refill queues [1, 8].
- Drain 3F7A18 (called from 3F7E38 every movie update = every 2 vblanks, before refill 3F7BA8, and again after it if the tail moved): calls callback [gp-0x7A60]=24CD04(ctx, ev, a2, a3) for the head entry; result -2 keeps the entry and stops the drain (strict FIFO), else pops.
- 24CD04 jump table 0x6EB008: ev1 -> 24CD58: busy (24CBFC: audio job [ctx+0x10] or video job [ctx+0xC] not done) -> -2, else 24CA3C pair. ev8 -> 24CDAC: busy -> -2; state 8 -> -2; frame [ctx+0x64] > 0 and < [ctx+0x6C] + [[ctx+0x48]] (group len 18) -> -2; else 24C7DC (take chunk: [ctx+0x6C]=frame, new [ctx+0x58] size), clear +0x7D.
- Observed: refill at frame 2, its ev1 delivered at 0x12; at 0x24: ev1 -> pair (v0 0), ev8 -> -2 (reads in flight), refill push [1,8], ev8 -> -2 again; 0x26 ev8 -> -2; at 0x36 [ctx+0x6C]=0x36 (ev8 taken), then refill pushes 1 then 8. One pair per 18-frame boundary.

## 33 VIF1 interrupt protocol per frame (PCSX2, 2026-11-16, level 5 after the upper-left door, savestate slot 4)
- Two VIF1 (INTC cause 5) interrupts per frame, one frame per vblank (~4.9M cyc): handler 2843D4 reads VIF1_MARK
  (0x10003C30) at 2843F8: first MARK=0x4000 (-> iSignalSema [0x649DE0] = sema 3, NO STC), ~0.5M cyc later MARK=0x2000
  (-> [0x649DE4]++, FBRST=8 STC at 284450).
- Sema 3 wakes the VIF1 service thread (fn 284268, own stack sp=0x64AD90): loop { wait (435A00); t7=[VIF1_MARK];
  [VIF1_MARK]=0; s2=t7&0xFFFF; if !(t7&0x4000) continue; FBRST=8 (STC, write at 2842B8 seen by watchpoint right after
  the 0x4000 IRQ); 2845DC(s2); 2845F8(s2) -> per-mark job object, virtual call [[obj]+0xC]; s1=0x10009000 (D1) }.
- So VIF1 STALLS on the IRQ-bit VIFcode until STC; the service thread restarts it after reading MARK 0x4000.
- Setup 2844C4..: CreateSema -> [0x649DE0]; AddIntcHandler(5, 2843D4); EnableIntc(5).

## §34 Level 5 door: which VIFcodes carry the IRQ bit (PCSX2 slot 4, RAM pattern search)
- 0xA6FD08 / 0xBDFD08 (double buffer): `07004000` MARK 0x4000 WITHOUT i-bit, then `91000000` FLUSH WITH i-bit.
- 0xA1550C / 0xB8550C: `11000000` FLUSH, then `87002000` MARK 0x2000 WITH i-bit.
- No `87004000` anywhere in RAM. Real VIF raises the interrupt only for the i-bit; MARK alone never interrupts.


## §35 Load-screen display (PCSX2 slot 5 = save load fade)
- sceGsPutDispEnv-like 0x51E3D4 copies env at 0x784700 to GS each frame, same values in play AND ~3 s into the load: PMODE 0x8063 (EN1+EN2, MMOD, AMOD, ALP 0x80), DISPFB1=DISPFB2=0x1070 (fbp 0x70, fbw 8, psm 0), DISPLAY1 0x001BF9FF_0203228C / DISPLAY2 ..0203328C (1-line offset).
- Frame draw 0x3B3A90 (from main loop 0x1037E8) keeps running during the load.


## MC (main character) selector - 2026-11-18 [pcsx2]
- Savestates 7 (female picked at char select) / 8 (male) diffed via eeMemory.bin in the .p2s zips.
- 0x649910 (u32, ELF .data): 1 = female (asset prefix g_), 0 = male (prefix b_). [CONFIRMED pcsx2 read watchpoint]
- Readers seen while loading the tutorial: 0x34A82C (player object create 'pl', passes it as a2 to 0x350C18),
  0x4E6EB4 (bnez -> female path), 0x435FB0 (generic getter, called from 0x4041C4/0x51E484 = script engine?),
  0x21FEBC. No WRITE during the tutorial stage load (write watchpoint, slot 7) -> set at char select / save load.
- Per-MC assets: player/{b,g}_<morph>/pl_{b,g}_<morph>.pck/.eff/.eft, demo/sNNNx_{b,g}.*, pl_g_nrm_skirt2 (female only).

## Scene / stage-change system - 2026-11-18 [pcsx2, slots 1 (hub -> woods_a) and 2 (woods_a -> woods_b)]
- Scene manager global 0x635530 = {cur scene*, next}. Scene thread loop 0x15A504: first frame calls vtable[0] (init),
  then each frame v0 = vtable[2](scene) (update); v0 != 0 -> v0 becomes the next scene. vtable[1] called on switch.
- Area scene (stage + spawn), vtable 0x6ADE10 = {init 0x4DDFA4, 0x4DE3BC, update 0x4DE1A4, 0x4DE42C, 0x4DE49C}.
  The in-level gameplay scene IS this type (slot 2 cur scene 0x88C140 has vtable 0x6ADE10).
  Object: +0x10 stage name[32] ("woods_b"), +0x30 spawn name[32] ("player_b1"), +0x50 u8 flag, +0x54, +0x58 ints.
  ctor 0x4DDF20(this, block[0x50]) ; factory 0x20C378(a0=stage*, a1=spawn*) -> obj (flag=1; spawn "" = default);
  factory 0x20C3F8 (5 callers). Callers wrap the result: v0 = 0x208BF4(obj) (allocs 0x20-byte wrapper vtable
  0x6ADA88, transition) and return it up the update chain (e.g. 0x4987B4).
  init 0x4DDFA4 -> 0x255784(stage name) builds "/stage/%s" (0x6EB830) and loads it.
- Stage-entry scene (hub -> level with mission screen), vtable 0x6AE2A8 = {init 0x4E5E54, 0x4E6A80, update 0x4E6D14, ..}.
  Object +0x10 stage name ("woods_a"); factory 0x4E5B90 (caller 0x22054C). init -> 0x255A4C(stage) compares with
  current stage name at 0x649650 and loads; writes state keys next_stage_choice / stage_progress_entered (0x3714F4).
- [recomp 2026-11-28] 0x649650 stays empty on warp-pad travel. The area loader 0x255784 writes "/stage/<name>" at
  0x649448 (read as travel_a, snowfesta_a, toyhouse_a, bay_a in replays); "/etc/..." there on title and mission screens.

## UI layers (2026-11-26, gameplay in hub, PCSX2 reads only)
- 2D queue manager at *0x006AF340 = 0x00794070: 35 entries of 0x20 bytes; +0x10 float depth = 4035.0 - index (confirmed in RAM). Add = sub_00508804 (via wrappers 0x24D0F4, 0x24CF88; 0x24D0F4 layer 16).
- SpriteLayer: ctor 0x51FD98, factory 0x288498(id, queue, count); object[0] = id+1 = manager index (static); submit at ~0x52028C. Live table 0x00650BB0[id]. Live in hub gameplay: ids 1,3,4,5,6,7,8,9,10,12,13,20,32.
- Static id hints: 1,3-7 ui_static (0x291918); 8 sc_live/sc_help; 9 button/gadget ring (0x2B5C08); 10 cs_biscuit health + timer (0x2A91D8); 12 fontcache; 23 s_enemyNum (0x2B167C). Breath meter name "ui_swimgauge" (0x2B0914), layer not yet identified.
- NOT yet verified: which ids are drawn by pause/gadget/load menus, and whether the depth value survives to the GS packet Z.
- Later (same day): recomp log shows layer depth does NOT reach GS Z. sub_00508E50 = per-frame reset of the layer queues; packet builder = *(*0x00649434+0x34) (accessors 0x3B7820 get / 0x3B7840 commit).
- UI quad writer (PCSX2 bp, hub): sub_0050897C(a0 = layer queue entry, a1 = quad struct), reached from sub_0024D030(layer, quad) used by SpriteLayer draw 0x52028C. Each quad = DMA cnt + VIF DIRECT + GIF REGLIST packet whose first datum is PRIM (0x14C/0x15C), vertex Z 0xFFFF0000; optional trailing A+D blocks of 0x30 if quad[1]!=0 and if quad[0]&1. Committed by sub_003B7798 (a1 = end, ra 0x508D94, s3 = queue entry, s2 = quad); PRIM qword = end - 0x70 - 0x30*trailers.
- Font drawer sub_001DF43C commits glyph runs via 0x3B7798 (ra 0x1DF85C, a1 = end); each glyph = VIF DIRECT 4qw GIF REGLIST (tag low64 0x6400000000008001) starting with PRIM 0x156 (PCSX2 bp, pause menu).

## Level-load white screen (user savestate slot 3), 2026-11-27 [pcsx2]
- White screen first renders normally (0x3B3A90 every vblank), then the load starts: repeated blocking waits in
  0x1DC578 (a2=1) and NO frame draw for >= 1.7 s (cycles 1857M..2354M). So the real game also stops drawing while it
  loads; the display keeps the last finished (white) frame. (An earlier note that it keeps rendering was wrong.)

## Frame-drop motion blur (2026-11-27)
- Routine 0x51E198 runs once per game frame. Elapsed time is in bus clock ticks (one vblank about 2457060); gaps over 20000000 are ignored. Thresholds at +0x360..+0x36C of the object at 0x784700.
- Settings byte 0x649DD8 enables the half-rate fallback: 1 in levels, 0 while loading. Half-rate flag at 0x784A70, blur counter u32 0x72D498 (0 = no blur).
- Console, slots 3, 6, 7, 8: the picture stays sharp; the fallback and blur branches were not taken after a level load.

## Beach sun and lens flare (GS dump refs/pcsx2_dumps/ref_sun.zst, one frame, 2026-11-29)
Screen 512x448, fbp 0x0000 psm00. After the 3D scene, before the HUD. No GS->EE readbacks anywhere in the dump.
1. Sprite over the sun's 24x24 rect (x171..195, y106..130): rgba 0, TEST 0x31001 (alpha never, FB only, Z always): clears alpha.
2. Same rect, z=0, rgba alpha 0x80, TEST 0x51001 (Z >= buffer): alpha 0x80 only where nothing wrote depth (open sky).
3. Textured sprite: the frame (tbp 0) -> 16x16 in fbp 0x0E00 (width 128). 4. Reduces fbp 0x0E00 onto itself further.
5. Sprite 512x448 into fbp 0 textured from tbp 0x0E00, ALPHA A,B,C,D=0,1,2,1 FIX=0: colour unchanged, only ALPHA written
   = fraction of the rect that was sky.
6. Four flare/sun draws (textures tbp 0x3FA0, 0x2C20, 0x2F40, 0x2F80; Z always at 0xFFFFFFFF) with ALPHA 0,2,1,1:
   Cs * Ad + Cd, i.e. additive, scaled by that visibility alpha.
7. Full-screen sprite afterwards restores the buffer (TEST 0x31001, FB only).

## Hiding the sea (seaside_a, 2026-12-01, memory writes approved by user, all restored)
- Model records: sea_a_sea01, sea_a_nami01..04 (name at +0, matrix at +0x50, translation y at +0x84, vis byte +0x32).
- Writing 0 to +0x32 of sea_a_sea01: value stays, sea still drawn. [CONFIRMED pcsx2: user view]
- Writing -100000.0 to +0x84: that model disappears and stays hidden. sea_a_sea01 = the water surface;
  sea_a_nami01..04 = foam around rocks and the net pattern. All five hidden: no water left, clean sand seabed and sky.

## Frame time step and smoothness (2026-12-04)
- 0x51E198: s0 at 0x51E2C0 = time since the stamp at 0x72D490 (bus ticks; a work time, about 0.67-0.69 vblank: 0x192F00, 0x19D700), used for the half-rate/blur thresholds. Settings 0x649DD0 = {0x006AF000, divider 1, 0x00880101, 0}.
- User, same PC: the console emulator is "buttery smooth" in spots where the recomp feels choppy.

## Cutscene near/far depth blur (user screenshots, PCSX2, 2026-12-10)
Scene stays visible, blurred in depth, with letterbox bars, on 'Of course!', 'I'm still putting the finishing touches on it' and '...change you into then! OK?'. The port showed full black with subtitles for this stretch.

## Result cutscene (end of level, DoF) [pcsx2 2026-12-14, slots 1/2]
- Plays inside hub scene travel_a (scene mgr 0x635530 -> area 0x8e0200, vtable 0x6ade10, stage 'travel_a', spawn ''). Slot 1 = loading screen after level end, slot 2 = inside cutscene. Area byte +4 goes 0 -> 1 when the cutscene starts.
- Demo names in RAM: npc_aki_cdemo_result01/03/04/08 (0x6e5cb0..), result_0N; lua event system (demo_enter/demo_exit, se_act_*.lua).
- Code at 0x22a110..0x22a16c loads npc_aki_cdemo_result04 (gates: globals 0x73b720/24/28, 0x647c5c) but was NOT hit on this run's path (bp at 0x22a13c/0x22a15c, cutscene started anyway).
- pcsx2_memory_diff returned 'No changes' across a state load although bytes differ: unreliable.

## Cutscene-active signal (Tomoki scene) [pcsx2 2026-12-15, slots 4 hub / 5 cutscene / 6 gameplay after]
- Word at 0x635530 -> object. Slot 5 (cutscene): 0x873b00 = area object, vtable 0x6ade10, name 'tomo_a', byte +4 = 1.
  Slot 4 (hub): -> object with vtable 0x6a5cd8 'DispBound'. Slot 6 (gameplay after): -> 0x862740 vtable 0x6a5cd8 'DispCenter'.
- Same pattern as the result cutscene (area vtable 0x6ade10, byte +4 0 -> 1 at start). Cutscene active =
  vtable([0x635530]) == 0x6ade10 && byte [obj+4] != 0. Guest 0x5e8a30 demo flag [obj+0x8a0] stayed 0 in the port (not usable).
- REFUTED by T201d replay: that pointer signal is also on in normal level gameplay (time attack).
- CONFIRMED signal: byte 0x74b226 = 1 in cutscenes, 0 in gameplay. Port F10 dumps: 4 cutscene dumps (Tomoki with/without
  subtitles + a second cutscene) = 1, 3 gameplay dumps (Tomoki after, a level) = 0. PCSX2: slot 5 = 1, slots 4/6 = 0.
  Weaker (still 1 in PCSX2 slot 6 just after the cutscene): 0x6493c0 (1/0), byte 0x647b1f (0x80/0), 0x649dd9 (0/1).
- PCSX2 MCP trap: read right after load_state can return the previous slot's memory; call pcsx2_status first.

## Boss cut-in (castle robot boss), 2026-12-16 [pcsx2]
- Class boss::Cutin: ctor 0x1099c0 (copy 0x109b34), vtable 0x6a33a8, update method 0x109ca8 (vtable slot 10).
  Fields: +0x5c anim handle, +0x60 float delay (counts down), +0x64/+0x65/+0x66 flags (0x66 = started).
  When the delay hits 0 it calls 0x38C088(handle,0) at 0x109d2c (starts the anim), then 0x38C0DC/0x38C158 each frame.
- In slot 1 the object existed (0x940c70, delay 0.35 s) and the start at 0x109d28 was hit, right when the fire breath begins.
- Window captures every 10-30 ms from slots 1 and 2 show NO visible overlay in PCSX2 (only the fire breath), so what
  this object draws is still unknown. Textures loaded in this stage: UI_yel_cutin1_3_m, UI_wht_cutin1_2_m.
- The ELF string "UI_blu_cutin1_m" (0x6b93c0) is used at 0x446cf4 via 0x10A16C, next to the monkey "mark" code (player side?).

## Camera controller (KBM plan, 2026-12-21) [CONFIRMED pcsx2, user turned the camera with the D-pad]
- The camera manager list is at 0x647A78 (begin) / 0x647A7C (end). Each entry points to a camera object (vtable +0x10 = per-frame update, called from the loop at 0x20BDF0).
- After the loop, 0x20BE1C-0x20BE44 passes eye 0x647AF0, target 0x647B00, up 0x647B10 and fov 0x647B20 to setCamera 0x2540E4. That calls lookAt 0x359EF8, which writes the view matrix 0x785B70 (through 0x406558).
- In a level state there were 2 cameras: 0x8CD7D0 (active, name "cam_uniq_1" near 0x647A90) and 0x8D1110 (no change while turning).
- YAW candidate: float x3 at active cam +0x230/+0x234/+0x238 (0x8CDA00..08). Value -1.337 -> 3.106 rad after ~1-2 s of D-pad turning (same in all 3 copies); followed by 2.0, 2.0 at +0x23C/+0x240. Other turning-related changes: +0x30..+0x4C (eye/target vectors), +0x3F0..+0x3FC, +0xBC0. The object is on the heap (per level): reach it through the 0x647A78 list.
- Not yet checked: whether writing yaw turns the camera, the pitch variable, the auto-follow behaviour.
- YAW write test [CONFIRMED pcsx2 2026-12-21]: wrote 3.106 -> 2.606 rad into all 3 copies at 0x8CDA00..08 while running. The game kept the value (still 2.606 after 1 s), and the final eye 0x647AF0 moved from (-649.2, -32.5, -573.2) to (-724.1, -32.5, -518.1) while the target stayed at the player: the camera orbits the player. So the mouse camera can write the yaw directly each frame (no hook needed for yaw). Pitch still unknown.
- PITCH [CONFIRMED pcsx2 2026-12-21, user moved the camera down ~1 s]: float x3 at active cam +0x24C/+0x250/+0x254 (0x8CDA1C..24): -0.786 -> -0.960 rad (same layout as yaw: 3 copies). -0.96 may be a clamp (not tested). +0x23C/+0x240 were 2.0/2.0 while turning and 0 at rest (likely turn speed or state). Also changes while pitching: +0x30..+0xF4 (eye/target vectors), +0x3F0..+0x3FC, +0xBC0, +0x710..+0x7D8.
- Second PCSX2 read (2026-12-21, another state): list 0x647A78 -> 0x922CD0..0x922CD8, entries 0x89D080 and 0x8A09B0. BOTH have vtable 0x6B19A8, so the vtable cannot tell the gameplay camera apart. Entry 0: yaw 0.897 x3 at +0x230, pitch 0.0 at +0x24C (not the -0.79 seen in the first level). Entry 1: yaw 1.5708 (pi/2) x3, pitch 0. KBM1 picks the first valid entry.
- PITCH RANGE [CONFIRMED pcsx2 seaside 2026-12-21, user held D-pad to each end]: "camera all the way up" = -0.960 (0xBF75BE09), "all the way down" = +1.2216 (0x3F9C61A8). The level starts at 0.0. So the game clamps pitch to [-0.960, +1.222]; KBM pitch limits must use these values.

## Player camera smoothing (pcsx2, 2026-12-21, seaside, cam obj 0x89EAD0 "player_camera")
- Yaw +0x230 = target (keeps a written value; drifts back slowly ~0.03-0.05/frame-batch = auto-follow), +0x234 = current
  (follows +0x230 within a frame or two), +0x238 = derived, rewritten every frame (writing it alone does nothing).
- Eye does NOT snap to the yaw: after yaw 0.914 -> 2.414, eye angle went 0.914 -> 1.40 -> 2.03 over several
  continue/pause samples, moving on a straight line (horizontal distance 55 -> 46 during the turn). That lag + pull-in
  is the "camera patch" feel of KBM2.
- obj+0x30 = camera eye, obj+0x40 = camera target; 0x20C078 blends the list cameras' eyes by weight into 0x647AF0.
  Smoothing helpers at 0x57F63C (linear curve f(t)=t), 0x57F64C (other curve); tween blocks with dt 1/60 and 0.5 s.
- Frame loop 0x20BE1C-44 passes eye/target/up BY VALUE (a1/a2/a3 = lq 0x647AF0/0x647B00/0x647B10) to setCamera
  0x2540E4; that reaches lookAt 0x406558 from ra 0x359F30 with a0=0x785B70 (the freecam hook point).
- Yaw convention: target - eye = R*(sin yaw, dy, cos yaw) (checked at yaw 0.914: (-43.6,..,-33.6) = -55*(0.792,0.610) for eye-target).

## TV studio screen capture (pcsx2, 2026-12-21, studio spot past the door)
- sceGsExecStoreImage = guest 0x404688 (config.toml). Callers: 0x28437C (in 0x284268), 0x51EC9C, 0x51EDAC (in 0x51EBE4).
- In the studio it fires at once while standing still, from 0x284268: a loop that polls VIF1_MARK 0x10003C30 until bit
  0x4000 (a MARK in the VIF1 stream = capture request id in the low bits), looks up a handler (0x2845DC/0x2845F8,
  vtable+0xC fills w/h/dst), builds the packet with 0x404548 at 0x73FB30, then StoreImage to dst (a1=0x0178C210).
- Packet: BITBLTBUF=0x00040000 (SBP 0, SBW 4 = 256 px, PSMCT32), TRXPOS 0,0, TRXREG 256x256 -> 256 KB read from VRAM 0.

## Camera manager (pcsx2, 2026-12-22)
- Manager at 0x647A78: list begin/end/cap at +0/+4/+8; **0x647A84 = active camera object** (seen = StationCam 0x922B60 while a station shot showed). Final view eye/target/up/fov at 0x647AF0/0x647B00/0x647B10/0x647B20 equal the active camera's +0x30/+0x40 byte for byte. Per-frame update 0x20BDC8 calls vtable+0x10 on every listed camera, then lookAt 0x2540E4 -> 0x359EF8 (fwd = target - eye). CONFIRMED normal play: 0x647A84 = 0x88BD90 = player_camera (vtable 0x6B19A8). Final eye x/z equal the active camera eye, y differed (-7.4 vs obj eye y), so the final view adds a height offset after the camera.
- player_camera layout (pcsx2 2026-12-22): +0x30 eye and +0x40 target at foot height; final eye = +0x30 + (+0x60) and final target = +0x40 + (+0x70); open floor +0x60=(0,26,0), +0x70=(0,17,0), eye.y==target.y, horizontal dist 55. Against a wall: horizontal dist 14.3, eye.y 6.7 below target, offsets unchanged. Real update = vtable+0x14 (0x31C90C, called from 0x20BE6C for every listed camera); it calls the mode routine (vtable+0x28), then timed interpolators (0x331AA8 vec / 0x331948 scalar; +0 time, +4 duration, +0x10 value) at +0x100/+0x1C0 (feed +0x60/+0x70), +0x140/+0x200/+0x274/+0x28C, then writes +0x30/+0x40/+0x60/+0x70 (+0x3E0 = shake added to both). Wall check sits in the mode routine (not yet traced).
- Camera wall check (pcsx2 2026-12-22): 0x320260(a0=camera obj, a1=qword start pos (x,y,z,1) = current final eye, a2=ptr to qword move vec (x,y,z,0)) clips the move against walls in place and returns v0=1 on hit; called from 0x31FAEC (vec at sp+0x60). Seen against a wall: vec (-2.66,6.64,40.6) -> (0,0,0), v0=1. Gated by cam+0x2BC bit0; pivot built from cam+0x40 and +0x1D0/+0x20C; scratch writes at cam+0x500.
- Inside 0x320260 (read from code, 2026-12-22): ray check 0x31D33C(a0=cam, a1=ptr qword start in / hit point out (caller passes sp+0x90 holding the start pos), a2=cam+0x500, a3=qword pivot (cam+0x40 target + offset +0x1D0/+0x20C), t0=qword far end = end + 35*unit(start-pivot)); v0 = hit. Caller then uses hit - 1.5*dir as the limit. The per-call move cap and wall sliding come after this in 0x320260 [INFERRED from code].
- 0x31D33C real call (pcsx2 2026-12-22, near a wall): a1 qword in = start (-76.28,-12.99,1216.7,1) = current final eye; t0 = far (-83.89,-7.35,1250.4,1) = start-side end + 35*dir; a3 = pivot (-64.17,-21.99,1163.0,1). Return v0=1, a1 qword out = hit point (-78.52,-11.33,1226.6, w=0.728) which lies on the segment start->far, w = fraction along it. CORRECTION from the code of 0x31D33C: it calls 0x29023C(a0=sp result, a1=a3 PIVOT, a2=t0 FAR, a3=0, t0=1) so the ray is PIVOT->FAR; a1 and a2 are outputs only (hit point qword, normal/aux). w=0.728 is the fraction along pivot->far (z 1163 -> 1250.4). [CONFIRMED pcsx2 + code]
- 0x31D33C reference calls (pcsx2 2026-12-22, from 0x320378, a1 out = 0x1FFFA60): OPEN pivot (-80.0,-22.0,1129.2) far (-57.9,-7.4,1215.9) -> v0=0, a1 untouched, ~15k cycles. NEAR (camera ~6 short of wall) pivot (-75.25,-22.0,950.6) far (11.69,-7.35,972.1) -> v0=1 hit (-16.49,-12.10,965.1) w=0.676 (~61 from pivot). PUSHED pivot (-50.97,-22.0,956.8) far (36.4,-19.2,978.4) -> v0=1 hit (-16.48,-20.88,965.3) w=0.395 (~35 from pivot), camera pulled in. Far = pivot + dir*(dist+35).

## Coin counter layout (2026-12-22, coins set to 1035 at 0x6499d4)
- Counter object holds the value at 0x942524 (heap) plus a 6-entry part order table; 6 part records 0xB8 apart from 0x1384790: num0, chip (icon), x (times sign), num1, num2, num3.
- Part rect floats at +0x60 (x0,y0,x1,y1): x 0.4341-0.4829, num0 0.4829, num1 0.5239, num2 0.5649, num3 0.6059 (x0; width 0.0488, y 0.0943-0.1567). num3 shows only from 1000 coins.
- Recomp draws num3 at fb x 382 instead of ~291 (others match), so num3's rect differs in the recomp.
