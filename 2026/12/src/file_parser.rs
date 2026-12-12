use std::fs::{File, read_to_string};
use std::io::{BufRead, BufReader, Read};

pub struct FileParser {
    file: File,
    contents: String,
}

impl FileParser {
    pub fn new(path: &str) -> Self {
        let file = File::open(path).unwrap_or_else(|_| {
            panic!("Could not find file \"{path}\"");
        });

        let mut ret_val = Self {
            file,
            contents: "".to_string(),
        };

        let mut reader = BufReader::new(&ret_val.file);
        reader.read_to_string(&mut ret_val.contents).unwrap();

        ret_val
    }

    pub fn get_str(&self) -> &str {
        self.contents.as_str()
    }
}

pub fn get_sections(input: &str) -> Vec<&str> {
    input.split("\n\n\n").collect()
}

#[inline(always)]
pub fn str_to_u32(input: impl AsRef<[u8]>) -> u32 {
    let input = input.as_ref();
    let mut n = 0u32;
    for c in input {
        n = n * 10 + (c - b'0') as u32;
    }
    n
}
