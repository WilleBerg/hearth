use rodio::source::{Buffered, Source};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink};
use std::io::Cursor;

type Clip = Buffered<Decoder<Cursor<&'static [u8]>>>;

// const SCROLL_SOUND_PATH: &str = "../../assets/audio/wood_click_lower.wav";
const SCROLL_SOUND_AMP: f32 = 0.5;

pub struct UISounds {
    sink: MixerDeviceSink,
    scroll: Clip,
}

impl UISounds {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let sink = DeviceSinkBuilder::open_default_sink()?;
        let bytes: &'static [u8] = include_bytes!("../../assets/audio/wood_click_lower.wav");
        let scroll = Decoder::new(Cursor::new(bytes))?.buffered();
        Ok(Self { sink, scroll })
    }

    pub fn scroll(&self) {
        self.sink
            .mixer()
            .add(self.scroll.clone().amplify(SCROLL_SOUND_AMP));
    }
}
