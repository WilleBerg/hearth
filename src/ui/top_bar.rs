use iced::{Alignment, Element, Padding, widget::{container, row, text}};
use jiff::{ZonedDateTime, Unit};

use crate::app::Message;

pub struct TopBar {
    pub time: Option<jiff::ZonedDateTime>,
}

impl TopBar {
    pub fn new() -> Self {
        Self {
            time: match ZonedDateTime::now().round(Unit::Minute) {
                Ok(time) => Some(time),
                Err(err) => {
                    eprintln!("Error loading time {err}");
                    None
                },
            },
        }
    }

    pub fn update(&mut self) {
        self.time = match ZonedDateTime::now().round(Unit::Minute) { 
            Ok(time) => Some(time),
            Err(err) => { 
                eprintln!("Failed to update top bar time: {err}");
                return;
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let (time_str, date_str) = match &self.time {
            Some(time) => {
                (time.strftime("%H:%M").to_string(), time.strftime("%a %-d %b").to_string())
            },
            None => {
                ("TIME_ERROR".to_string(), "DATE_ERROR".to_string())
            }
        };
        row![
            text(time_str).size(48),
            container(text(date_str).size(24)).padding(Padding { bottom: 6.0, ..Padding::ZERO}),
        ]
        .align_y(Alignment::End)
        .into()
    }
}
