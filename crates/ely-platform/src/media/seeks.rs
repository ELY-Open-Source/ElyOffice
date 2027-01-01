//! One seek at a time: AVPlayer loses some that meet.

/// What the player does next.
#[derive(Debug, PartialEq)]
pub enum Next {
    Seek(f64),
    Play,
}

/// The seek under way, and what followed it.
#[derive(Default)]
pub struct Seeks {
    under_way: bool,
    wanted: Option<f64>,
    play: bool,
}

impl Seeks {
    /// Only the newest place counts.
    pub fn seek(&mut self, to: f64) {
        self.wanted = Some(to);
    }

    pub fn play(&mut self) {
        self.play = true;
    }

    pub fn pause(&mut self) {
        self.play = false;
    }

    /// The seek under way has ended.
    pub fn ended(&mut self) {
        self.under_way = false;
    }

    /// Whether it plays once the seeks are done.
    pub fn will_play(&self) -> bool {
        self.play
    }

    pub fn next(&mut self) -> Option<Next> {
        if self.under_way {
            return None;
        }
        if let Some(to) = self.wanted.take() {
            self.under_way = true;
            return Some(Next::Seek(to));
        }
        std::mem::take(&mut self.play).then_some(Next::Play)
    }
}

#[cfg(test)]
mod tests {
    use super::{Next, Seeks};

    #[test]
    fn a_seek_meeting_another_waits_and_the_newest_wins() {
        let mut seeks = Seeks::default();
        seeks.seek(0.0);
        assert_eq!(seeks.next(), Some(Next::Seek(0.0)));
        seeks.seek(0.5);
        seeks.seek(0.9);
        assert_eq!(seeks.next(), None, "one is under way");
        seeks.ended();
        assert_eq!(seeks.next(), Some(Next::Seek(0.9)));
        seeks.ended();
        assert_eq!(seeks.next(), None);
    }

    #[test]
    fn a_loop_plays_once_it_is_back_at_its_start() {
        let mut seeks = Seeks::default();
        seeks.seek(0.0);
        seeks.play();
        assert_eq!(seeks.next(), Some(Next::Seek(0.0)));
        assert_eq!(seeks.next(), None);
        assert!(seeks.will_play());
        seeks.ended();
        assert_eq!(seeks.next(), Some(Next::Play));
        assert!(!seeks.will_play());
        assert_eq!(seeks.next(), None, "it starts once");
    }

    #[test]
    fn a_pause_during_a_seek_keeps_it_paused() {
        let mut seeks = Seeks::default();
        seeks.seek(0.0);
        seeks.play();
        seeks.next();
        seeks.pause();
        seeks.seek(0.9);
        seeks.ended();
        assert_eq!(seeks.next(), Some(Next::Seek(0.9)));
        seeks.ended();
        assert_eq!(seeks.next(), None, "paused");
    }
}
