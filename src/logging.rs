use core::io::{Result, Write};

use spin::Mutex;

const LOGGER_COUNT: usize = 16;

pub static GLOBAL_LOGGER: Mutex<LoggerRegister> = Mutex::new(LoggerRegister::new());

pub type Logger = dyn Write + Send + Sync;

pub struct LoggerRegister {
    loggers: [Option<&'static Mutex<Logger>>; LOGGER_COUNT]
}

impl LoggerRegister {
    const fn new() -> Self {
        Self {
            loggers: [const { None }; 16]
        }
    }

    pub fn enroll(&mut self, logger: &'static Mutex<Logger>) {
        for slot in &mut self.loggers {
            if !slot.is_some() {
                *slot = Some(logger);
                return;
            }
        }
    }
}

// TODO: `Err` handling
impl Write for LoggerRegister {
    fn write(&mut self, buf: &[u8]) -> Result<usize> {
        for logger in &self.loggers {
            if let Some(logger) = logger {
                let _ = logger.lock().write(buf);
            }
        }

        Ok(buf.len()) // < Lying to avoid a panic!
    }

    fn flush(&mut self) -> Result<()> {
        for logger in &mut self.loggers {
            if let Some(logger) = logger {
                let _ = logger.lock().flush();
            }
        }
        Ok(())
    }
}
