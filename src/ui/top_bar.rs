use iced::{Alignment, Element, Padding, widget::{container, row, text}};
use jiff::{ZonedDateTime, Unit};
use log::error;

use crate::{app::{LaunchState, Message}, config::AppEntry};

pub struct TopBar {
    pub time: Option<jiff::ZonedDateTime>,
    // WARN: This might make more sense to store on app level.
    pub currently_running: std::collections::HashSet<AppEntry>,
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
            currently_running: std::collections::HashSet::new(),
        }
    }

    pub fn update(&mut self, launch_state: &LaunchState, apps: &Vec<AppEntry>) {
        self.time = match ZonedDateTime::now().round(Unit::Minute) { 
            Ok(time) => Some(time),
            Err(err) => { 
                eprintln!("Failed to update top bar time: {err}");
                return;
            }
        };
        if !launch_state.is_idle() {
            let app_index = launch_state.get_index().expect("Will never not be idle.");
            match apps.get(app_index) {
                Some(app_entry) => {
                    self.add_currently_running(app_entry.clone());
                },
                None => {
                    error!("[Top bar] Could not extract index {app_index} out of apps list {apps:#?}");
                },
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        // TODO: Add currently running icon to top bar. Reuse svg code from tile.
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

    fn add_currently_running(&mut self, running_app_entry: AppEntry) {
        self.currently_running.insert(running_app_entry);
    }

    fn remove_currently_running(&mut self, stopped_app_entry: &AppEntry) {
        self.currently_running.remove(stopped_app_entry);
    }
}
