use crate::sbi::console_putchar;
use core::fmt::{self, Write};

struct Stdout;

#[derive(Debug, PartialEq, PartialOrd)]
pub enum LogLevel {
    ERROR = 1,
    WARN = 2,
    INFO = 3,
    DEBUG = 4,
    TRACE = 5,
}

impl Write for Stdout {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for c in s.chars() {
            console_putchar(c as usize);
        }
        Ok(())
    }
}

pub fn print(args: fmt::Arguments) {
    Stdout.write_fmt(args).unwrap();
}

const LOG_THRESHOLD: &str = match option_env!("LOG") {
    Some(v) => v,
    None => "INFO",
};

pub fn log_internal(level: &str, color_code: &str, args: fmt::Arguments) {
    if !should_log(level) {
        return;
    }
    print(format_args!(
        "\x1b[{}m[{:>5}] {}\x1b[0m\n",
        color_code, level, args
    ));
}

fn should_log(level: &str) -> bool {
    let threshold = match LOG_THRESHOLD {
        "ERROR" => 1,
        "WARN" => 2,
        "INFO" => 3,
        "DEBUG" => 4,
        "TRACE" => 5,
        _ => 3, // 默认 INFO
    };

    let current = match level {
        "ERROR" => 1,
        "WARN" => 2,
        "INFO" => 3,
        "DEBUG" => 4,
        "TRACE" => 5,
        _ => 0,
    };

    current <= threshold
}

#[macro_export]
macro_rules! print {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!($fmt $(, $($arg)+)?));
    }
}

#[macro_export]
macro_rules! println {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::print(format_args!(concat!($fmt, "\n") $(, $($arg)+)?));
    }
}

#[macro_export]
macro_rules! error {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::log_internal("ERROR", "31", format_args!($fmt $(, $($arg)+)?))
    }
}

#[macro_export]
macro_rules! warn {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::log_internal("WARN", "93", format_args!($fmt $(, $($arg)+)?))
    }
}

#[macro_export]
macro_rules! info {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::log_internal("INFO", "34", format_args!($fmt $(, $($arg)+)?))
    }
}

#[macro_export]
macro_rules! debug {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::log_internal("DEBUG", "32", format_args!($fmt $(, $($arg)+)?))
    }
}

#[macro_export]
macro_rules! trace {
    ($fmt: literal $(, $($arg: tt)+)?) => {
        $crate::console::log_internal("TRACE", "90", format_args!($fmt $(, $($arg)+)?))
    }
}
