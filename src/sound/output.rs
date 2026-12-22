//! Getting sound out of the computer: a stream of 16-bit stereo samples to
//! the system's own sound, through what every system already has (ALSA on
//! Linux, which PipeWire and PulseAudio answer to; waveOut on Windows;
//! Audio Queues on macOS), so there is nothing extra to install, to build
//! the app or to run it. Each plays on whatever output the system has
//! chosen, and follows when that changes.
//!
//! `write` waits until there is room for more: that keeps the time.

use super::mix::BLOCK;

/// How many blocks are kept waiting to be played: a tenth of a second, so
/// a busy moment is never heard, and a sound still comes when it should.
const WAITING: usize = 10;
const RATE: u32 = 48_000;

pub use system::Output;

#[cfg(not(any(windows, target_os = "macos")))]
mod system {
    use super::{BLOCK, RATE, WAITING};
    use libloading::Library;
    use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
    use std::io::Write;
    use std::process::{Child, Command, Stdio};
    use std::sync::OnceLock;

    type Pcm = *mut c_void;

    /// ALSA's library, looked up as the app runs.
    struct Alsa {
        writei: unsafe extern "C" fn(Pcm, *const c_void, c_ulong) -> c_long,
        recover: unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int,
        drop: unsafe extern "C" fn(Pcm) -> c_int,
        close: unsafe extern "C" fn(Pcm) -> c_int,
        pcm: Pcm,
    }

    pub enum Output {
        #[allow(private_interfaces)]
        Alsa(Alsa),
        /// PulseAudio's own player, fed through a pipe, where ALSA has no
        /// way to the desktop's sound.
        Player(Child),
    }

    /// In the place of ALSA's own messages on the terminal: what goes wrong
    /// is told in the app. (Called with more arguments than it takes, which
    /// a C function may be.)
    unsafe extern "C" fn no_message() {}

    impl Alsa {
        fn open() -> Result<Alsa, String> {
            // Kept until the app closes: PipeWire's part of it is not made to
            // be unloaded and loaded again each time there is sound.
            static LIBRARY: OnceLock<Library> = OnceLock::new();
            let library = match LIBRARY.get() {
                Some(l) => l,
                None => {
                    let l = ["libasound.so.2", "libasound.so"]
                        .iter()
                        // SAFETY: loading ALSA runs only its own start-up code.
                        .find_map(|n| unsafe { Library::new(n) }.ok())
                        .ok_or("ALSA's library is not installed")?;
                    LIBRARY.get_or_init(|| l)
                }
            };
            // SAFETY: the types are those of alsa/pcm.h and alsa/error.h, and
            // the library stays loaded.
            unsafe {
                macro_rules! find {
                    ($name:literal, $kind:ty) => {
                        *library
                            .get::<$kind>(concat!($name, "\0").as_bytes())
                            .map_err(|e| e.to_string())?
                    };
                }
                let quiet = find!(
                    "snd_lib_error_set_handler",
                    unsafe extern "C" fn(unsafe extern "C" fn()) -> c_int
                );
                let open = find!(
                    "snd_pcm_open",
                    unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int
                );
                let set = find!(
                    "snd_pcm_set_params",
                    unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int
                );
                let writei = find!(
                    "snd_pcm_writei",
                    unsafe extern "C" fn(Pcm, *const c_void, c_ulong) -> c_long
                );
                let recover = find!(
                    "snd_pcm_recover",
                    unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int
                );
                let drop = find!("snd_pcm_drop", unsafe extern "C" fn(Pcm) -> c_int);
                let close = find!("snd_pcm_close", unsafe extern "C" fn(Pcm) -> c_int);
                quiet(no_message);
                let mut pcm: Pcm = std::ptr::null_mut();
                let failed = open(&mut pcm, c"default".as_ptr(), 0, 0);
                if failed < 0 {
                    return Err(format!("ALSA has no output (error {failed})"));
                }
                let alsa = Alsa {
                    writei,
                    recover,
                    drop,
                    close,
                    pcm,
                };
                // 16-bit little-endian (2), left and right in turn (3),
                // changing the rate where the card has another.
                let wait = (WAITING * BLOCK) as u32 * 1000 / (RATE / 1000);
                let failed = set(pcm, 2, 3, 2, RATE, 1, wait);
                if failed < 0 {
                    return Err(format!("ALSA refused the format (error {failed})"));
                }
                Ok(alsa)
            }
        }

        fn write(&mut self, mut samples: &[i16]) -> Result<(), String> {
            let mut tries = 0;
            while !samples.is_empty() {
                // SAFETY: `samples` holds the frames it is said to, two
                // samples each, and `pcm` is open until `self` is dropped.
                let n = unsafe {
                    (self.writei)(
                        self.pcm,
                        samples.as_ptr().cast(),
                        (samples.len() / 2) as c_ulong,
                    )
                };
                if n > 0 {
                    samples = &samples[(n as usize * 2).min(samples.len())..];
                    continue;
                }
                // Ran dry, or the computer slept: go on from here.
                tries += 1;
                // SAFETY: as above.
                let failed = unsafe { (self.recover)(self.pcm, n as c_int, 1) };
                if failed < 0 || tries > 5 {
                    return Err(format!("ALSA stopped (error {n})"));
                }
            }
            Ok(())
        }
    }

    impl Drop for Alsa {
        fn drop(&mut self) {
            // SAFETY: `pcm` is open, and not used after this.
            unsafe {
                (self.drop)(self.pcm);
                (self.close)(self.pcm);
            }
        }
    }

    impl Output {
        pub fn open() -> Result<Output, String> {
            let why = match Alsa::open() {
                Ok(a) => return Ok(Output::Alsa(a)),
                Err(why) => why,
            };
            let mut child = Command::new("pacat")
                .args(["--raw", "--format=s16le", "--channels=2"])
                .arg(format!("--rate={RATE}"))
                .arg("--latency-msec=100")
                .arg("--client-name=VeloForge")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| why.clone())?;
            // One that cannot reach the desktop's sound stops at once.
            std::thread::sleep(std::time::Duration::from_millis(150));
            match child.try_wait() {
                Ok(None) => Ok(Output::Player(child)),
                _ => Err(why),
            }
        }

        pub fn name(&self) -> &'static str {
            match self {
                Output::Alsa(_) => "ALSA",
                Output::Player(_) => "pacat",
            }
        }

        pub fn write(&mut self, samples: &[i16]) -> Result<(), String> {
            match self {
                Output::Alsa(a) => a.write(samples),
                Output::Player(c) => {
                    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
                    let pipe = c.stdin.as_mut().ok_or("pacat has no input")?;
                    pipe.write_all(&bytes).map_err(|e| format!("pacat: {e}"))
                }
            }
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            if let Output::Player(c) = self {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
    }
}

#[cfg(windows)]
mod system {
    use super::{BLOCK, RATE, WAITING};
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Media::Audio::{
        waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
        waveOutWrite, CALLBACK_NULL, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_FORMAT_PCM, WAVE_MAPPER,
        WHDR_DONE,
    };

    const HEADER: u32 = std::mem::size_of::<WAVEHDR>() as u32;

    /// The system's default output. The blocks and their headers stay where
    /// they are in memory (boxed) while Windows plays from them.
    pub struct Output {
        device: HWAVEOUT,
        headers: Box<[WAVEHDR; WAITING]>,
        blocks: Box<[[i16; BLOCK * 2]; WAITING]>,
        next: usize,
    }

    impl Output {
        pub fn open() -> Result<Output, String> {
            let format = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM as u16,
                nChannels: 2,
                nSamplesPerSec: RATE,
                nAvgBytesPerSec: RATE * 4,
                nBlockAlign: 4,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut device: HWAVEOUT = std::ptr::null_mut();
            // SAFETY: `format` is read before the call returns, and Windows
            // calls nothing back.
            let failed =
                unsafe { waveOutOpen(&mut device, WAVE_MAPPER, &format, 0, 0, CALLBACK_NULL) };
            if failed != 0 {
                return Err(format!("Windows has no sound output (error {failed})"));
            }
            let mut out = Output {
                device,
                // SAFETY: a header is plain numbers and pointers, all of
                // which may be 0.
                headers: Box::new(unsafe { std::mem::zeroed() }),
                blocks: Box::new([[0; BLOCK * 2]; WAITING]),
                next: 0,
            };
            for (h, b) in out.headers.iter_mut().zip(out.blocks.iter_mut()) {
                h.lpData = b.as_mut_ptr().cast();
                h.dwBufferLength = std::mem::size_of_val(b) as u32;
                // SAFETY: the header and its block live as long as `device`.
                let failed = unsafe { waveOutPrepareHeader(device, h, HEADER) };
                if failed != 0 {
                    return Err(format!("Windows refused the sound (error {failed})"));
                }
                // Free to be filled.
                h.dwFlags |= WHDR_DONE;
            }
            Ok(out)
        }

        pub fn name(&self) -> &'static str {
            "Windows audio"
        }

        /// `samples` is one block.
        pub fn write(&mut self, samples: &[i16]) -> Result<(), String> {
            let h: *mut WAVEHDR = &mut self.headers[self.next];
            let since = Instant::now();
            // SAFETY: `h` is one of our headers; Windows sets its flags from
            // another thread, so they are read afresh each time.
            while unsafe { std::ptr::read_volatile(&raw const (*h).dwFlags) } & WHDR_DONE == 0 {
                if since.elapsed() > Duration::from_secs(1) {
                    return Err("Windows stopped playing".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            let block = &mut self.blocks[self.next];
            let n = samples.len().min(block.len());
            block[..n].copy_from_slice(&samples[..n]);
            block[n..].fill(0);
            self.next = (self.next + 1) % WAITING;
            // SAFETY: the header is prepared and Windows is done with it.
            let failed = unsafe {
                (*h).dwFlags &= !WHDR_DONE;
                waveOutWrite(self.device, h, HEADER)
            };
            if failed != 0 {
                return Err(format!("Windows stopped playing (error {failed})"));
            }
            Ok(())
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            // SAFETY: once reset, Windows holds none of the headers.
            unsafe {
                waveOutReset(self.device);
                for h in self.headers.iter_mut() {
                    waveOutUnprepareHeader(self.device, h, HEADER);
                }
                waveOutClose(self.device);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::{BLOCK, RATE, WAITING};
    use std::ffi::c_void;
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::time::Duration;

    /// `AudioStreamBasicDescription` (CoreAudioTypes).
    #[repr(C)]
    struct Format {
        rate: f64,
        id: u32,
        flags: u32,
        bytes_per_packet: u32,
        frames_per_packet: u32,
        bytes_per_frame: u32,
        channels: u32,
        bits: u32,
        reserved: u32,
    }

    /// `AudioQueueBuffer` (AudioToolbox).
    #[repr(C)]
    struct Buffer {
        capacity: u32,
        data: *mut c_void,
        size: u32,
        user: *mut c_void,
        packets_capacity: u32,
        packets: *mut c_void,
        packets_count: u32,
    }

    type Queue = *mut c_void;

    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        fn AudioQueueNewOutput(
            format: *const Format,
            done: extern "C" fn(*mut c_void, Queue, *mut Buffer),
            user: *mut c_void,
            run_loop: *mut c_void,
            mode: *const c_void,
            flags: u32,
            queue: *mut Queue,
        ) -> i32;
        fn AudioQueueAllocateBuffer(queue: Queue, bytes: u32, buffer: *mut *mut Buffer) -> i32;
        fn AudioQueueEnqueueBuffer(
            queue: Queue,
            buffer: *mut Buffer,
            packets: u32,
            described: *const c_void,
        ) -> i32;
        fn AudioQueueStart(queue: Queue, at: *const c_void) -> i32;
        fn AudioQueueDispose(queue: Queue, now: u8) -> i32;
    }

    /// The system's default output.
    pub struct Output {
        queue: Queue,
        /// Buffers played and free to fill again (as numbers: a pointer
        /// does not cross threads).
        free: Receiver<usize>,
        /// Where the queue sends them: at a fixed place until it is gone.
        done: *mut Sender<usize>,
        waiting: usize,
        started: bool,
    }

    /// A buffer has been played (on the queue's own thread).
    extern "C" fn played(user: *mut c_void, _: Queue, buffer: *mut Buffer) {
        // SAFETY: `user` is the `Sender` of `Output::done`, which is freed
        // only after the queue is.
        let _ = unsafe { &*user.cast::<Sender<usize>>() }.send(buffer as usize);
    }

    impl Output {
        pub fn open() -> Result<Output, String> {
            let format = Format {
                rate: RATE as f64,
                id: u32::from_be_bytes(*b"lpcm"),
                // Whole numbers with a sign, packed.
                flags: 4 | 8,
                bytes_per_packet: 4,
                frames_per_packet: 1,
                bytes_per_frame: 4,
                channels: 2,
                bits: 16,
                reserved: 0,
            };
            let (tx, free) = channel();
            let mut out = Output {
                queue: std::ptr::null_mut(),
                free,
                done: Box::into_raw(Box::new(tx)),
                waiting: 0,
                started: false,
            };
            // SAFETY: as AudioQueue.h describes; with no run loop given, the
            // queue calls `played` on a thread of its own.
            unsafe {
                let failed = AudioQueueNewOutput(
                    &format,
                    played,
                    out.done.cast(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    0,
                    &mut out.queue,
                );
                if failed != 0 {
                    out.queue = std::ptr::null_mut();
                    return Err(format!("macOS has no sound output (error {failed})"));
                }
                for _ in 0..WAITING {
                    let mut buffer = std::ptr::null_mut();
                    let failed =
                        AudioQueueAllocateBuffer(out.queue, (BLOCK * 4) as u32, &mut buffer);
                    if failed != 0 {
                        return Err(format!("macOS refused the sound (error {failed})"));
                    }
                    played(out.done.cast(), out.queue, buffer);
                }
            }
            Ok(out)
        }

        pub fn name(&self) -> &'static str {
            "macOS audio"
        }

        /// `samples` is one block.
        pub fn write(&mut self, samples: &[i16]) -> Result<(), String> {
            let buffer = self
                .free
                .recv_timeout(Duration::from_secs(2))
                .map_err(|_| "macOS stopped playing")? as *mut Buffer;
            let n = samples.len().min(BLOCK * 2);
            // SAFETY: the queue has given the buffer back, and it holds a
            // block; it is the queue's own, so freed with it.
            unsafe {
                std::ptr::copy_nonoverlapping(samples.as_ptr(), (*buffer).data.cast(), n);
                (*buffer).size = (n * 2) as u32;
                let failed = AudioQueueEnqueueBuffer(self.queue, buffer, 0, std::ptr::null());
                if failed != 0 {
                    return Err(format!("macOS stopped playing (error {failed})"));
                }
                // Some in hand before it starts.
                self.waiting += 1;
                if !self.started && self.waiting >= WAITING / 2 {
                    self.started = true;
                    let failed = AudioQueueStart(self.queue, std::ptr::null());
                    if failed != 0 {
                        return Err(format!("macOS has no sound output (error {failed})"));
                    }
                }
            }
            Ok(())
        }
    }

    impl Drop for Output {
        fn drop(&mut self) {
            // SAFETY: disposed of at once, the queue calls nothing back
            // after this, so the sender can go too.
            unsafe {
                if !self.queue.is_null() {
                    AudioQueueDispose(self.queue, 1);
                }
                drop(Box::from_raw(self.done));
            }
        }
    }
}
