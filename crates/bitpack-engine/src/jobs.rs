use crate::{Error, Result};
use serde::Serialize;
use std::{
    io::{Read, Write},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub processed: u64,
    pub current_file: String,
}

pub struct Control<'a> {
    pub cancelled: &'a AtomicBool,
    pub notify: &'a dyn Fn(Progress),
    pub processed: u64,
    last: Instant,
}

impl<'a> Control<'a> {
    pub fn new(cancelled: &'a AtomicBool, notify: &'a dyn Fn(Progress)) -> Self {
        Self {
            cancelled,
            notify,
            processed: 0,
            last: Instant::now(),
        }
    }
    pub fn check(&self) -> Result<()> {
        if self.cancelled.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        Ok(())
    }
    pub fn copy(
        &mut self,
        reader: &mut (impl Read + ?Sized),
        writer: &mut (impl Write + ?Sized),
        name: &str,
        limit: u64,
    ) -> Result<u64> {
        let mut buffer = [0_u8; 65536];
        let mut written = 0_u64;
        loop {
            self.check()?;
            let count = reader.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            written = written
                .checked_add(count as u64)
                .ok_or_else(|| Error::Invalid("Streaming byte count overflow.".into()))?;
            if written > limit {
                return Err(Error::Invalid("Streaming output limit exceeded".into()));
            }
            writer.write_all(&buffer[..count])?;
            self.advance(count as u64, name);
        }
        Ok(written)
    }
    pub fn advance(&mut self, bytes: u64, name: &str) {
        self.processed = self.processed.saturating_add(bytes);
        if self.last.elapsed() >= Duration::from_millis(75) {
            (self.notify)(Progress {
                processed: self.processed,
                current_file: name.into(),
            });
            self.last = Instant::now();
        }
    }
}
