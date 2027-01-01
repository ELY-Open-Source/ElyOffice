use std::{
    cell::{Cell, RefCell},
    path::Path,
    ptr::NonNull,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use block2::RcBlock;
use objc2::{
    AllocAnyThread, MainThreadMarker,
    rc::Retained,
    runtime::{AnyObject, Bool},
};
use objc2_av_foundation::{
    AVMediaTypeAudio, AVMediaTypeVideo, AVPlayer, AVPlayerItem, AVPlayerItemOutput,
    AVPlayerItemStatus, AVPlayerItemVideoOutput,
};
use objc2_core_foundation::CFRetained;
use objc2_core_media::{CMTime, CMTimeFlags};
use objc2_core_video::kCVPixelBufferPixelFormatTypeKey;
use objc2_foundation::{NSDictionary, NSNumber, NSString, NSURL};

use super::{
    State,
    seeks::{Next, Seeks},
};

/// Biplanar full-range YCbCr, as GPUI's surfaces draw.
const PIXELS: u32 = u32::from_be_bytes(*b"420f");

pub struct Player {
    player: Retained<AVPlayer>,
    item: Retained<AVPlayerItem>,
    output: Retained<AVPlayerItemVideoOutput>,
    seeks: RefCell<Seeks>,
    /// Set by AVPlayer, on a thread of its own.
    sought: Arc<AtomicBool>,
    paused: Cell<bool>,
}

fn seconds(time: CMTime) -> Option<f64> {
    (time.flags.contains(CMTimeFlags::Valid) && !time.flags.contains(CMTimeFlags::Indefinite))
        .then(|| time.value as f64 / time.timescale as f64)
}

impl Player {
    pub fn open(path: &Path) -> anyhow::Result<Self> {
        let mtm = MainThreadMarker::new()
            .ok_or_else(|| anyhow::anyhow!("media plays on the main thread"))?;
        let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
        let player = unsafe { AVPlayer::playerWithURL(&url, mtm) };
        let item = unsafe { player.currentItem() }
            .ok_or_else(|| anyhow::anyhow!("no player item for {}", path.display()))?;
        // The key is a CFString; NSString is its toll-free twin.
        let key: &NSString =
            unsafe { &*(kCVPixelBufferPixelFormatTypeKey as *const _ as *const NSString) };
        let format = NSNumber::new_u32(PIXELS);
        let value: &AnyObject = &format;
        let attributes = NSDictionary::<NSString, AnyObject>::from_slices(&[key], &[value]);
        let output = unsafe {
            AVPlayerItemVideoOutput::initWithPixelBufferAttributes(
                AVPlayerItemVideoOutput::alloc(),
                Some(&attributes),
            )
        };
        unsafe { item.addOutput(&output as &AVPlayerItemOutput) };
        Ok(Player {
            player,
            item,
            output,
            seeks: RefCell::default(),
            sought: Arc::default(),
            paused: Cell::new(true),
        })
    }

    pub fn state(&self) -> State {
        match unsafe { self.item.status() } {
            AVPlayerItemStatus::ReadyToPlay => {
                if let Some(track) = self.unplayable() {
                    return State::Failed(format!(
                        "its {track} track is in a format this system cannot play"
                    ));
                }
                let size = unsafe { self.item.presentationSize() };
                let video = (size.width > 0.0 && size.height > 0.0)
                    .then(|| (size.width.round() as u32, size.height.round() as u32));
                State::Ready {
                    seconds: seconds(unsafe { self.item.duration() }).unwrap_or(0.0),
                    video,
                }
            }
            AVPlayerItemStatus::Failed => {
                let reason = unsafe { self.item.error() }
                    .map(|error| error.localizedDescription().to_string())
                    .unwrap_or_else(|| "the system player gave no reason".into());
                State::Failed(reason)
            }
            _ => State::Loading,
        }
    }

    /// A track the system cannot play: no half playback.
    fn unplayable(&self) -> Option<String> {
        let tracks = unsafe { self.item.asset().tracks() };
        let track = tracks.iter().find(|track| !unsafe { track.isPlayable() })?;
        let kind = unsafe { track.mediaType() };
        let is = |known: Option<&NSString>| known.is_some_and(|known| *known == *kind);
        Some(if is(unsafe { AVMediaTypeVideo }) {
            "video".into()
        } else if is(unsafe { AVMediaTypeAudio }) {
            "sound".into()
        } else {
            kind.to_string()
        })
    }

    /// Goes on where a seek ended.
    fn go_on(&self) {
        let next = {
            let mut seeks = self.seeks.borrow_mut();
            if self.sought.swap(false, Ordering::AcqRel) {
                seeks.ended();
            }
            seeks.next()
        };
        match next {
            Some(Next::Seek(to)) => self.start_seek(to),
            Some(Next::Play) => unsafe { self.player.play() },
            None => {}
        }
    }

    fn start_seek(&self, to: f64) {
        let at = |value, timescale| CMTime {
            value,
            timescale,
            flags: CMTimeFlags::Valid,
            epoch: 0,
        };
        let (time, exact) = (at((to * 600.0).round() as i64, 600), at(0, 1));
        let sought = self.sought.clone();
        let ended = RcBlock::new(move |finished: Bool| {
            if !finished.as_bool() {
                log::warn!("media: a seek was cut short");
            }
            sought.store(true, Ordering::Release);
        });
        unsafe {
            self.player
                .seekToTime_toleranceBefore_toleranceAfter_completionHandler(
                    time, exact, exact, &ended,
                )
        }
    }

    pub fn play(&self) {
        self.paused.set(false);
        self.seeks.borrow_mut().play();
        self.go_on();
    }

    pub fn pause(&self) {
        self.paused.set(true);
        self.seeks.borrow_mut().pause();
        unsafe { self.player.pause() }
    }

    pub fn playing(&self) -> bool {
        // Paused or not, a seek that waits goes on.
        self.go_on();
        // The rate falls some 60 ms after a pause.
        !self.paused.get()
            && (self.seeks.borrow().will_play() || (unsafe { self.player.rate() }) > 0.0)
    }

    pub fn position(&self) -> f64 {
        self.go_on();
        seconds(unsafe { self.player.currentTime() }).unwrap_or(0.0)
    }

    pub fn seek(&self, to: f64) {
        self.seeks.borrow_mut().seek(to);
        self.go_on();
    }

    pub fn frame(&self) -> Option<super::Frame> {
        let now = unsafe { self.item.currentTime() };
        if !unsafe { self.output.hasNewPixelBufferForItemTime(now) } {
            return None;
        }
        let buffer = unsafe {
            self.output
                .copyPixelBufferForItemTime_itemTimeForDisplay(now, std::ptr::null_mut())
        }?;
        let raw = Retained::into_raw(buffer);
        // The copy hands its one reference over.
        Some(unsafe { CFRetained::from_raw(NonNull::new_unchecked(raw)) })
    }
}
