use std::{
    f32::consts::TAU,
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    time::Duration,
};

const RATE: usize = 48_000;
const BLOCK: usize = RATE / 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cue {
    Shot(WeaponSound),
    Hit,
    Explosion,
    Reload,
    Purchase,
    Wave,
    Defeat,
    Victory,
    Click,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponSound {
    Pistol,
    Magnum,
    Compact,
    Rifle,
    Shotgun,
    Heavy,
    Sniper,
    Launcher,
    Blade,
    Blunt,
    Saw,
}

impl Cue {
    pub fn shot(id: &str) -> Self {
        Self::Shot(match id {
            "desert_eagle" => WeaponSound::Magnum,
            "mp5" | "uzi" | "p90" => WeaponSound::Compact,
            "ak_47" | "m4a1" | "famas" => WeaponSound::Rifle,
            "remington_870" | "spas_12" | "aa_12" => WeaponSound::Shotgun,
            "m249" | "rpk" | "minigun" => WeaponSound::Heavy,
            "dragunov" | "barrett_m82" => WeaponSound::Sniper,
            "m79" => WeaponSound::Launcher,
            "knife" | "machete" => WeaponSound::Blade,
            "bat" | "axe" => WeaponSound::Blunt,
            "chainsaw" => WeaponSound::Saw,
            _ => WeaponSound::Pistol,
        })
    }
}

#[derive(Clone)]
#[cfg_attr(feature = "client", derive(bevy::prelude::Resource))]
pub struct Audio(SyncSender<(Cue, u8)>);

impl Audio {
    pub fn start() -> Self {
        let (sender, receiver) = sync_channel(12);
        let _ = std::thread::Builder::new()
            .name("effects".into())
            .spawn(move || mix(receiver));
        Self(sender)
    }

    pub fn play(&self, cue: Cue, volume: u8) {
        if volume > 0 {
            let _ = self.0.try_send((cue, volume.min(100)));
        }
    }
}

struct Voice {
    position: usize,
    length: usize,
    phase: f32,
    start: f32,
    end: f32,
    noise: f32,
    gain: f32,
    filter: f32,
    response: f32,
}

impl Voice {
    fn new((cue, volume): (Cue, u8)) -> Self {
        let (ms, start, end, noise) = match cue {
            Cue::Shot(sound) => match sound {
                WeaponSound::Pistol => (145, 240., 38., 0.72),
                WeaponSound::Magnum => (210, 175., 44., 0.64),
                WeaponSound::Compact => (82, 430., 86., 0.80),
                WeaponSound::Rifle => (118, 340., 55., 0.73),
                WeaponSound::Shotgun => (310, 126., 36., 0.83),
                WeaponSound::Heavy => (146, 165., 50., 0.66),
                WeaponSound::Sniper => (390, 260., 40., 0.83),
                WeaponSound::Launcher => (260, 138., 34., 0.46),
                WeaponSound::Blade => (180, 1080., 310., 0.94),
                WeaponSound::Blunt => (126, 95., 42., 0.38),
                WeaponSound::Saw => (168, 104., 258., 0.47),
            },
            Cue::Hit => (85, 125., 65., 0.46),
            Cue::Explosion => (420, 150., 28., 0.82),
            Cue::Reload => (100, 2650., 740., 0.55),
            Cue::Purchase => (115, 760., 1660., 0.06),
            Cue::Wave => (385, 175., 560., 0.12),
            Cue::Defeat => (620, 250., 42., 0.28),
            Cue::Victory => (530, 410., 1320., 0.08),
            Cue::Click => (35, 1220., 890., 0.2),
        };
        Self {
            position: 0,
            length: ms * RATE / 1000,
            phase: 0.,
            start,
            end,
            noise,
            gain: f32::from(volume) * 150.,
            filter: 0.,
            response: match cue {
                Cue::Shot(WeaponSound::Blade | WeaponSound::Blunt | WeaponSound::Launcher) => 0.12,
                Cue::Shot(WeaponSound::Shotgun | WeaponSound::Heavy) => 0.34,
                Cue::Shot(WeaponSound::Saw | WeaponSound::Magnum) => 0.55,
                Cue::Shot(_) => 0.84,
                _ => 1.,
            },
        }
    }

    fn add(&mut self, output: &mut [f32], seed: &mut u32) {
        for sample in output.iter_mut().take(self.length - self.position) {
            let t = self.position as f32 / self.length as f32;
            let amplitude = (1. - t) * (1. - t) * (self.position as f32 / 32.).min(1.);
            self.phase += TAU * (self.start + (self.end - self.start) * t) / RATE as f32;
            *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let grain = *seed as i32 as f32 / i32::MAX as f32;
            self.filter += (grain - self.filter) * self.response;
            *sample += self.gain
                * amplitude
                * (self.phase.sin() * (1. - self.noise) + self.filter * self.noise);
            self.position += 1;
        }
    }
}

fn mix(receiver: Receiver<(Cue, u8)>) {
    let mut voices = Vec::with_capacity(8);
    let mut seed = 1;
    while let Ok(event) = receiver.recv() {
        let Some(mut output) = device::Output::open() else {
            return;
        };
        voices.push(Voice::new(event));
        loop {
            for cue in receiver.try_iter().take(8 - voices.len()) {
                voices.push(Voice::new(cue));
            }
            let mut samples = [0.; BLOCK];
            for voice in &mut voices {
                voice.add(&mut samples, &mut seed)
            }
            voices.retain(|v| v.position < v.length);
            if !output.write(&samples.map(|s| s as i16)) {
                voices.clear();
                break;
            }
            if voices.is_empty() {
                match receiver.recv_timeout(Duration::from_secs(1)) {
                    Ok(cue) => voices.push(Voice::new(cue)),
                    Err(_) => break,
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
mod device {
    use std::ffi::c_void;
    type Handle = *mut c_void;
    #[link(name = "aaudio")]
    unsafe extern "C" {
        fn AAudio_createStreamBuilder(builder: *mut Handle) -> i32;
        fn AAudioStreamBuilder_setSampleRate(builder: Handle, rate: i32);
        fn AAudioStreamBuilder_setChannelCount(builder: Handle, channels: i32);
        fn AAudioStreamBuilder_setFormat(builder: Handle, format: i32);
        fn AAudioStreamBuilder_openStream(builder: Handle, stream: *mut Handle) -> i32;
        fn AAudioStreamBuilder_delete(builder: Handle) -> i32;
        fn AAudioStream_requestStart(stream: Handle) -> i32;
        fn AAudioStream_write(
            stream: Handle,
            buffer: *const i16,
            frames: i32,
            timeout_ns: i64,
        ) -> i32;
        fn AAudioStream_close(stream: Handle) -> i32;
    }

    pub struct Output(Handle);
    impl Output {
        pub fn open() -> Option<Self> {
            let mut builder = std::ptr::null_mut();
            let mut stream = std::ptr::null_mut();
            unsafe {
                if AAudio_createStreamBuilder(&mut builder) != 0 {
                    return None;
                }
                AAudioStreamBuilder_setSampleRate(builder, super::RATE as i32);
                AAudioStreamBuilder_setChannelCount(builder, 1);
                AAudioStreamBuilder_setFormat(builder, 1);
                let result = AAudioStreamBuilder_openStream(builder, &mut stream);
                AAudioStreamBuilder_delete(builder);
                if result != 0 {
                    return None;
                }
                let output = Self(stream);
                (AAudioStream_requestStart(stream) == 0).then_some(output)
            }
        }
        pub fn write(&mut self, mut samples: &[i16]) -> bool {
            while !samples.is_empty() {
                let sent = unsafe {
                    AAudioStream_write(self.0, samples.as_ptr(), samples.len() as i32, 100_000_000)
                };
                if sent <= 0 {
                    return false;
                }
                samples = &samples[sent as usize..];
            }
            true
        }
    }
    impl Drop for Output {
        fn drop(&mut self) {
            unsafe {
                AAudioStream_close(self.0);
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod device {
    use std::ffi::{c_char, c_void};
    type Handle = *mut c_void;

    #[link(name = "libasound.so.2", kind = "dylib", modifiers = "+verbatim")]
    unsafe extern "C" {
        fn snd_pcm_open(pcm: *mut Handle, name: *const c_char, stream: i32, mode: i32) -> i32;
        fn snd_pcm_set_params(
            pcm: Handle,
            format: i32,
            access: i32,
            channels: u32,
            rate: u32,
            resample: i32,
            latency_us: u32,
        ) -> i32;
        fn snd_pcm_writei(pcm: Handle, buffer: *const i16, frames: usize) -> isize;
        fn snd_pcm_recover(pcm: Handle, error: i32, silent: i32) -> i32;
        fn snd_pcm_close(pcm: Handle) -> i32;
    }

    pub struct Output(Handle);
    impl Output {
        pub fn open() -> Option<Self> {
            let mut pcm = std::ptr::null_mut();
            const S16_LE: i32 = 2;
            const RW_INTERLEAVED: i32 = 3;
            unsafe {
                if snd_pcm_open(&mut pcm, c"default".as_ptr(), 0, 0) < 0 {
                    return None;
                }
                let output = Self(pcm);
                (snd_pcm_set_params(
                    pcm,
                    S16_LE,
                    RW_INTERLEAVED,
                    1,
                    super::RATE as u32,
                    1,
                    50_000,
                ) == 0)
                    .then_some(output)
            }
        }
        pub fn write(&mut self, mut samples: &[i16]) -> bool {
            while !samples.is_empty() {
                let mut sent = unsafe { snd_pcm_writei(self.0, samples.as_ptr(), samples.len()) };
                if sent < 0 && unsafe { snd_pcm_recover(self.0, sent as i32, 1) } == 0 {
                    sent = unsafe { snd_pcm_writei(self.0, samples.as_ptr(), samples.len()) };
                }
                if sent <= 0 {
                    return false;
                }
                samples = &samples[sent as usize..];
            }
            true
        }
    }
    impl Drop for Output {
        fn drop(&mut self) {
            unsafe {
                snd_pcm_close(self.0);
            }
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "linux")))]
mod device {
    pub struct Output;
    impl Output {
        pub fn open() -> Option<Self> {
            None
        }
        pub fn write(&mut self, _: &[i16]) -> bool {
            false
        }
    }
}
