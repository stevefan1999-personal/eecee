use core::fmt::{self, Write};

use typed_builder::TypedBuilder;

#[derive(TypedBuilder)]
pub struct BufferedLastChar<'a, W> {
    inner: &'a mut W,
    buffer: Option<char>,
}

impl<'a, W: Write> BufferedLastChar<'a, W> {
    pub fn new(inner: &'a mut W) -> Self {
        Self {
            inner,
            buffer: None,
        }
    }

    pub fn last_char(&self) -> Option<char> {
        self.buffer
    }

    pub fn trim_if_newline(&mut self) {
        if self.buffer == Some('\n') {
            self.buffer = None;
        }
    }

    pub fn finish(self) -> fmt::Result {
        if let Some(ch) = self.buffer {
            write!(self.inner, "{}", ch)?;
        }
        Ok(())
    }
}

impl<W: Write> Write for BufferedLastChar<'_, W> {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for ch in s.chars() {
            // Flush previous buffered character
            if let Some(prev) = self.buffer {
                write!(self.inner, "{}", prev)?;
            }
            // Buffer current character
            self.buffer = Some(ch);
        }
        Ok(())
    }
}
