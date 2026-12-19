//! Horizontal addressing subset used by the SSD1306 driver. Keep all eight pages.
pub struct Oled {
    pub data_bytes: usize,
    ram: [u8; 1024],
    x: u8,
    page: u8,
    cols: [u8; 2],
    pages: [u8; 2],
    pending: Vec<u8>,
    pub tall: bool,
}
impl Default for Oled {
    fn default() -> Self {
        Self {
            data_bytes: 0,
            ram: [0; 1024],
            x: 0,
            page: 0,
            cols: [0, 127],
            pages: [0, 7],
            pending: vec![],
            tall: false,
        }
    }
}
impl Oled {
    pub fn lower_pixels(&self) -> bool {
        self.ram[512..].iter().any(|x| *x != 0)
    }
    pub fn write(&mut self, packet: &[u8]) -> Result<(), ()> {
        let (&control, bytes) = packet.split_first().ok_or(())?;
        if control == 64 {
            for &b in bytes {
                self.ram[self.page as usize * 128 + self.x as usize] = b;
                self.data_bytes += 1;
                if self.x == self.cols[1] {
                    self.x = self.cols[0];
                    self.page = if self.page == self.pages[1] {
                        self.pages[0]
                    } else {
                        self.page + 1
                    };
                } else {
                    self.x += 1;
                }
            }
            return Ok(());
        }
        if control != 0 {
            return Err(());
        }
        self.pending.extend(bytes);
        while let Some(&cmd) = self.pending.first() {
            let size = match cmd {
                0x21 | 0x22 => 3,
                0x20 | 0x81 | 0xa8 | 0xd3 | 0xd5 | 0xd9 | 0xda | 0xdb | 0x8d => 2,
                _ => 1,
            };
            if self.pending.len() < size {
                break;
            }
            let c = &self.pending;
            match cmd {
                0x21 | 0x22 if c[1] > c[2] || c[2] > if cmd == 0x21 { 127 } else { 7 } => {
                    return Err(())
                }
                0x21 => {
                    self.cols = [c[1], c[2]];
                    self.x = c[1];
                }
                0x22 => {
                    self.pages = [c[1], c[2]];
                    self.page = c[1];
                }
                0xa8 => self.tall = c[1] == 63,
                0x20 if c[1] != 0 => return Err(()),
                _ => {}
            }
            self.pending.drain(..size);
        }
        Ok(())
    }
}
