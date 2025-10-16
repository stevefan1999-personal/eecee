use core::fmt;
use core::fmt::Display;
use core::fmt::Formatter;
use core::fmt::Write;
use core::iter::repeat_n;

use itertools::{Format, Itertools};
use typed_builder::TypedBuilder;

#[derive(Clone, Copy, TypedBuilder)]
pub struct IndentContext<'a> {
    token: &'a str,
    level: usize,
}

impl<'a> IndentContext<'a> {
    #[inline(always)]
    pub fn new(token: &str) -> IndentContext<'_> {
        IndentContext { token, level: 0 }
    }

    #[inline(always)]
    pub fn indentation(&self) -> Format<'_, impl Iterator<Item = &'a str>> {
        repeat_n(self.token, self.level).format("")
    }

    #[inline(always)]
    pub fn indent(&self, increment: usize) -> IndentContext<'_> {
        IndentContext {
            token: self.token,
            level: self.level + increment,
        }
    }

    #[inline(always)]
    pub fn dedent(&self, decrement: usize) -> IndentContext<'_> {
        IndentContext {
            token: self.token,
            level: self.level.saturating_sub(decrement),
        }
    }

    #[inline(always)]
    pub fn display<T: IndentDisplay>(&self, value: &'a T) -> impl Display {
        struct DisplayWithContext<'a, T: IndentDisplay> {
            value: &'a T,
            context: &'a IndentContext<'a>,
        }

        impl<T: IndentDisplay> Display for DisplayWithContext<'_, T> {
            #[inline(always)]
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                IndentDisplay::fmt(
                    self.value,
                    &mut IndentedFormatter::new_dyn(f, *self.context),
                )
            }
        }

        DisplayWithContext {
            value,
            context: self,
        }
    }
}

pub trait IndentDisplay {
    fn fmt<'a>(&'a self, f: &mut IndentedFormatter<'a>) -> fmt::Result;
}

#[derive(TypedBuilder)]
pub struct IndentedFormatter<'f> {
    f: &'f mut dyn fmt::Write,
    context: IndentContext<'f>,
    at_line_start: bool,
}

impl<'f> IndentedFormatter<'f> {
    #[inline(always)]
    pub fn new_dyn(f: &'f mut dyn fmt::Write, context: IndentContext<'f>) -> Self {
        Self {
            f,
            context,
            at_line_start: true,
        }
    }

    #[inline(always)]
    pub fn indented(&mut self) -> Result<&mut Self, fmt::Error> {
        if self.at_line_start {
            write!(self.f, "{}", self.context.indentation())?;
            self.at_line_start = false;
        }
        Ok(self)
    }

    #[inline(always)]
    pub fn indent(&mut self, increment: usize) -> IndentedFormatter<'_> {
        IndentedFormatter {
            f: self.f,
            context: self.context.indent(increment),
            at_line_start: self.at_line_start,
        }
    }
}

impl Write for IndentedFormatter<'_> {
    #[inline(always)]
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.f.write_str(s)?;
        if s.ends_with('\n') {
            self.at_line_start = true;
        }
        Ok(())
    }
}
