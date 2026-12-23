use std::io::Read;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::inflate_flags::{
    TINFL_FLAG_HAS_MORE_INPUT, TINFL_FLAG_STOP_ON_BLOCK_BOUNDARY,
};
use miniz_oxide::inflate::core::{BlockBoundaryState, DecompressorOxide, decompress};

use super::archive::{Disk, Entry};

const RING: usize = 256 * 1024;
const WINDOW: usize = 32 * 1024;
const INPUT: usize = 64 * 1024;
const ONE_STEP: u64 = 16 * 1024 * 1024;

#[data]
#[derive(Clone, Default)]
pub struct Unpacked {
    pub parts: Vec<String>,
    pub size: u64,
    at: u64,
    bits: u8,
    held: u8,
}

pub enum Outcome {
    Whole,
    Paused,
    Broken,
}

struct Output {
    ring: Vec<u8>,
    at: usize,
    upload: blobs::Upload,
    written: u64,
}

impl Output {
    fn take(&mut self, length: usize) -> Result<()> {
        self.upload.write(&self.ring[self.at..self.at + length])?;
        self.at = (self.at + length) % RING;
        self.written += length as u64;
        Ok(())
    }
}

pub fn blobs_of(parts: &[String]) -> Result<Vec<Blob>> {
    parts.iter().map(|part| blobs::get(part)).collect()
}

impl Unpacked {
    fn window(&self) -> Result<Vec<u8>> {
        let mut disk = Disk::over(blobs_of(&self.parts)?);
        disk.move_to(self.size.saturating_sub(WINDOW as u64));
        let mut held = Vec::new();
        disk.read_to_end(&mut held).ok();
        Ok(held)
    }

    fn keep(&mut self, output: Output) -> Result<()> {
        self.size += output.written;
        let blob = output.upload.finish()?;
        blob.keep()?;
        self.parts.push(blob.id);
        Ok(())
    }

    pub fn go_on(&mut self, source: &Blob, entry: &Entry, start: u64) -> Result<Outcome> {
        let mut ring = vec![0; RING];
        let window = self.window()?;
        ring[..window.len()].copy_from_slice(&window);
        let mut output = Output {
            ring,
            at: window.len(),
            upload: blobs::create("part", "application/octet-stream")?,
            written: 0,
        };
        let mut disk = Disk::of(source.clone());
        disk.move_to(start + self.at);
        let mut input = disk.take(entry.packed.saturating_sub(self.at));
        let outcome = if entry.is_packed {
            self.inflate(&mut input, &mut output)?
        } else {
            self.copy(&mut input, &mut output)?
        };
        if !matches!(outcome, Outcome::Broken) {
            self.keep(output)?;
        }
        Ok(outcome)
    }

    fn copy(&mut self, input: &mut impl Read, output: &mut Output) -> Result<Outcome> {
        output.at = 0;
        while output.written < ONE_STEP {
            let Ok(length) = input.read(&mut output.ring) else {
                return Ok(Outcome::Broken);
            };
            if length == 0 {
                return Ok(Outcome::Whole);
            }
            output.take(length)?;
            output.at = 0;
            self.at += length as u64;
        }
        Ok(Outcome::Paused)
    }

    fn inflate(&mut self, input: &mut impl Read, output: &mut Output) -> Result<Outcome> {
        let mut state = Box::new(if self.at == 0 {
            DecompressorOxide::new()
        } else {
            DecompressorOxide::from_block_boundary_state(&BlockBoundaryState {
                num_bits: self.bits,
                bit_buf: self.held,
                ..BlockBoundaryState::default()
            })
        });
        let mut held = vec![0; INPUT];
        let (mut from, mut to) = (0, 0);
        let flags = TINFL_FLAG_HAS_MORE_INPUT | TINFL_FLAG_STOP_ON_BLOCK_BOUNDARY;
        loop {
            if from == to {
                from = 0;
                to = input.read(&mut held).unwrap_or(0);
            }
            let is_dry = to == 0;
            let part = &held[from..to];
            let (status, read, made) =
                decompress(&mut state, part, &mut output.ring, output.at, flags);
            from += read;
            self.at += read as u64;
            output.take(made)?;
            match status {
                TINFLStatus::Done => return Ok(Outcome::Whole),
                TINFLStatus::HasMoreOutput => {}
                TINFLStatus::NeedsMoreInput if !is_dry => {}
                TINFLStatus::BlockBoundary if output.written < ONE_STEP => {}
                TINFLStatus::BlockBoundary => {
                    let Some(paused) = state.block_boundary_state() else {
                        return Ok(Outcome::Broken);
                    };
                    self.bits = paused.num_bits;
                    self.held = paused.bit_buf;
                    return Ok(Outcome::Paused);
                }
                _ => return Ok(Outcome::Broken),
            }
        }
    }
}
