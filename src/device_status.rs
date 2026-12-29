use crate::device_status::StatusCommand::{SetStatus, ShowOnce};
use smart_leds::{RGB8, SmartLedsWrite};
use std::sync::mpsc;
use std::time::Duration;
use ws2812_esp32_rmt_driver::Ws2812Esp32Rmt;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeviceStatus {
    None,
    Ok,
    WifiProvisioning,
    WifiDisconnected,
    WifiCredentialsSaved,
}

struct LedAction {
    color: RGB8,
    duration: Duration,
}

impl LedAction {
    pub fn new(color: RGB8, millis: u64) -> Self {
        Self {
            color,
            duration: Duration::from_millis(millis),
        }
    }
}

const BRIGHTNESS: u8 = 4; // 0 = off, 255 = full brightness

const fn dim(color: RGB8) -> RGB8 {
    RGB8::new(
        (color.r as u16 * BRIGHTNESS as u16 / 255) as u8,
        (color.g as u16 * BRIGHTNESS as u16 / 255) as u8,
        (color.b as u16 * BRIGHTNESS as u16 / 255) as u8,
    )
}

const COLOR_OFF: RGB8 = RGB8::new(0, 0, 0);
const COLOR_GREEN: RGB8 = dim(RGB8::new(0, 255, 0));
const COLOR_BLUE: RGB8 = dim(RGB8::new(0, 0, 255));
const COLOR_AMBER: RGB8 = dim(RGB8::new(255, 191, 0));

enum StatusCommand {
    SetStatus(DeviceStatus),
    ShowOnce(DeviceStatus),
}

pub struct StatusIndicator {
    sender: mpsc::Sender<StatusCommand>,
    current_status: DeviceStatus,
}

impl StatusIndicator {
    // let mut persistent_status: Option<DeviceStatus> = None;

    pub fn new(led: Ws2812Esp32Rmt<'static>) -> std::io::Result<Self> {
        let (sender, receiver) = mpsc::channel();

        std::thread::Builder::new()
            .name("status-led".into())
            .spawn(move || Self::run(led, receiver))?;

        Ok(Self {
            sender,
            current_status: DeviceStatus::None,
        })
    }

    pub fn set_status(&mut self, status: DeviceStatus) {
        if self.current_status == status {
            return;
        }

        if self.sender.send(SetStatus(status)).is_ok() {
            self.current_status = status;
        }
    }

    pub fn show_once(&self, status: DeviceStatus) {
        self.sender.send(ShowOnce(status)).ok();
    }

    fn run(mut led: Ws2812Esp32Rmt<'static>, receiver: mpsc::Receiver<StatusCommand>) {
        let Ok(command) = receiver.recv() else {
            return;
        };

        let mut current_status = match command {
            SetStatus(status) => status,
            ShowOnce(status) => {
                Self::display_uninterruptedly(&mut led, status);
                DeviceStatus::None
            }
        };

        loop {
            let current_pattern_steps = Self::status_to_steps(current_status);

            for step in current_pattern_steps {
                let _ = led.write([step.color]);
                match receiver.recv_timeout(step.duration) {
                    Ok(SetStatus(status)) => {
                        current_status = status;
                        break;
                    }
                    Ok(ShowOnce(status)) => {
                        Self::display_uninterruptedly(&mut led, status);
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        // do nothing, continue pattern
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        return;
                    }
                }
            }
        }
    }

    fn display_uninterruptedly(led: &mut Ws2812Esp32Rmt<'static>, status: DeviceStatus) {
        for step in Self::status_to_steps(status) {
            let _ = led.write([step.color]);
            std::thread::sleep(step.duration);
        }
    }

    fn status_to_steps(status: DeviceStatus) -> Vec<LedAction> {
        match status {
            DeviceStatus::Ok => {
                vec![
                    LedAction::new(COLOR_GREEN, 1000),
                    LedAction::new(COLOR_OFF, 1000),
                ]
            }
            DeviceStatus::WifiDisconnected => {
                vec![
                    LedAction::new(COLOR_AMBER, 200),
                    LedAction::new(COLOR_OFF, 200),
                    LedAction::new(COLOR_AMBER, 200),
                    LedAction::new(COLOR_OFF, 1400),
                ]
            }
            DeviceStatus::WifiProvisioning => {
                vec![
                    LedAction::new(COLOR_BLUE, 500),
                    LedAction::new(COLOR_OFF, 500),
                ]
            }
            DeviceStatus::WifiCredentialsSaved => {
                vec![
                    LedAction::new(COLOR_OFF, 200),
                    LedAction::new(COLOR_GREEN, 200),
                    LedAction::new(COLOR_OFF, 200),
                    LedAction::new(COLOR_GREEN, 200),
                    LedAction::new(COLOR_OFF, 200),
                    LedAction::new(COLOR_GREEN, 200),
                    LedAction::new(COLOR_OFF, 200),
                ]
            }
            DeviceStatus::None => {
                vec![LedAction::new(COLOR_OFF, 100)]
            }
        }
    }
}
