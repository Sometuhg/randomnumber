use std::fs::File;
use std::io::{self, Read}; 

#[derive(Debug)]
pub struct TrueRng {
    file: File,
    buffer: [u8; 512],
    valid_len: usize,
    pos: usize,
}

impl TrueRng {
    pub fn new() -> io::Result<Self> {
        let file = File::open("/dev/urandom")?;
        
        Ok(TrueRng {
            file,
            buffer: [0u8; 512],
            valid_len: 0,     // start empty (lazy refill)
            pos: 0,
        })
    }

    fn refill(&mut self) -> io::Result<()> {
        // read() is here bcuz (returns how many bytes we actually got)
        // and not read_exact() 
        self.valid_len = self.file.read(&mut self.buffer)?;
        self.pos = 0;
        Ok(())
    }

    /// Get the next random u32 
    pub fn next_u32(&mut self) -> io::Result<u32> {
        // If we don't have enough bytes left → refill
        if self.pos + 4 > self.valid_len {
            self.refill()?;
            
            // Safety check after refill
            if self.valid_len < 4 {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "Not enough bytes from /dev/urandom",
                ));
            }
        }

        let bytes = [
            self.buffer[self.pos],
            self.buffer[self.pos + 1],
            self.buffer[self.pos + 2],
            self.buffer[self.pos + 3],
        ];

        self.pos += 4;

        Ok(u32::from_be_bytes(bytes))
    }


    pub fn next_u32_bounded(&mut self, n: u32)-> io::Result<u32>{
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "max cannot be zero",
            ));
        }
        
        let threshold = u32::MAX -(u32::MAX % n);

        loop{
            let x = self.next_u32()?;

            if x < threshold {
                return Ok(x % n);
            }
        }
        
    }
}



fn main() -> io::Result<()> {
    let mut rng = TrueRng::new()?;


    let mut counts = [0u32; 6];
    for _ in 0..60_000 {
    let roll = rng.next_u32_bounded(6)? as usize;
        counts[roll] += 1;
    }
    for (face, count) in counts.iter().enumerate() {
        println!("face {}: {}", face + 1, count % 6 + 1);
    }

    Ok(())
}
