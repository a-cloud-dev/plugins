#[derive(Default)]
pub struct Dots {
    last: u8,
    is_begun: bool,
}

impl Dots {
    pub fn feed(&mut self, bytes: &[u8], out: &mut Vec<u8>) {
        out.reserve(bytes.len() + 64);
        for byte in bytes.iter().copied() {
            let is_start = !self.is_begun || self.last == b'\n' || self.last == b'\r';
            if self.last == b'\r' && byte != b'\n' {
                out.push(b'\n');
            }
            match byte {
                b'\n' if self.last != b'\r' => out.push(b'\r'),
                b'.' if is_start => out.push(b'.'),
                _ => {}
            }
            out.push(byte);
            self.last = byte;
            self.is_begun = true;
        }
    }

    pub fn end(self, out: &mut Vec<u8>) {
        match self.last {
            b'\n' => {}
            b'\r' => out.push(b'\n'),
            _ => out.extend_from_slice(b"\r\n"),
        }
        out.extend_from_slice(b".\r\n");
    }
}
