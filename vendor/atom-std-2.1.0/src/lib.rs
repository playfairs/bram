#[unsafe(no_mangle)]
pub extern "C" fn atom_std_min(a: i32, b: i32) -> i32 {
    a.min(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn atom_std_max(a: i32, b: i32) -> i32 {
    a.max(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn atom_std_abs(a: i32) -> i32 {
    a.wrapping_abs()
}

pub fn print(text: &str, newline: bool) -> i32 {
    atr::write_text(text, newline)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atom_std_print(ptr: *const u8, len: usize, newline: i32) -> i32 {
    unsafe { atr::atr_print(ptr, len, newline) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_math() {
        assert_eq!(atom_std_min(4, -2), -2);
        assert_eq!(atom_std_max(4, -2), 4);
        assert_eq!(atom_std_abs(-9), 9);
        assert_eq!(atom_std_abs(i32::MIN), i32::MIN);
    }
}

pub fn length(value: &str) -> i32 {
    value.len() as i32
}

pub fn equal(left: &str, right: &str) -> bool {
    left == right
}

pub fn process_run(executable: &str, argument: &str, extra: &str) -> i32 {
    match std::process::Command::new(executable)
        .arg(argument)
        .arg(extra)
        .status()
    {
        Ok(status) => i32::from(status.code().unwrap_or(1)),
        Err(_) => 1,
    }
}

pub fn process_shell(command: &str, argument: &str) -> i32 {
    match std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(command)
        .arg("bram-storage")
        .arg(argument)
        .status()
    {
        Ok(status) => i32::from(status.code().unwrap_or(1)),
        Err(_) => 1,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atom_std_process_run(
    executable: *const u8,
    executable_len: usize,
    argument: *const u8,
    argument_len: usize,
    extra: *const u8,
    extra_len: usize,
) -> i32 {
    if executable.is_null() || argument.is_null() || extra.is_null() {
        return 1;
    }
    let executable = unsafe {
        std::str::from_utf8(std::slice::from_raw_parts(executable, executable_len)).unwrap_or("")
    };
    let argument = unsafe {
        std::str::from_utf8(std::slice::from_raw_parts(argument, argument_len)).unwrap_or("")
    };
    let extra =
        unsafe { std::str::from_utf8(std::slice::from_raw_parts(extra, extra_len)).unwrap_or("") };
    process_run(executable, argument, extra)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atom_std_process_shell(
    command: *const u8,
    command_len: usize,
    argument: *const u8,
    argument_len: usize,
) -> i32 {
    if command.is_null() || argument.is_null() {
        return 1;
    }
    let command = unsafe {
        std::str::from_utf8(std::slice::from_raw_parts(command, command_len)).unwrap_or("")
    };
    let argument = unsafe {
        std::str::from_utf8(std::slice::from_raw_parts(argument, argument_len)).unwrap_or("")
    };
    process_shell(command, argument)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atom_std_equal(
    left: *const u8,
    left_len: usize,
    right: *const u8,
    right_len: usize,
) -> i32 {
    if left_len != right_len {
        return 0;
    }
    if left_len == 0 {
        return 1;
    }
    if left.is_null() || right.is_null() {
        return 0;
    }
    let a = unsafe { std::slice::from_raw_parts(left, left_len) };
    let b = unsafe { std::slice::from_raw_parts(right, right_len) };
    i32::from(a == b)
}

pub fn arg_count(args: &[String]) -> i32 {
    i32::try_from(args.len()).unwrap_or(i32::MAX)
}

pub fn arg_get(args: &[String], index: i32) -> Option<&str> {
    usize::try_from(index)
        .ok()
        .and_then(|i| args.get(i))
        .map(String::as_str)
}

#[unsafe(no_mangle)]
pub extern "C" fn atom_std_arg_count() -> i32 {
    i32::try_from(std::env::args_os().skip(1).count()).unwrap_or(i32::MAX)
}

#[unsafe(no_mangle)]
pub extern "C" fn atom_std_arg_get(index: i32) -> *const u8 {
    let arg = usize::try_from(index)
        .ok()
        .and_then(|i| std::env::args_os().skip(1).nth(i));
    let Some(arg) = arg else {
        let message = b"Atom runtime error: argument index out of bounds";
        unsafe { atr::atr_panic(message.as_ptr(), message.len()) }
    };
    let text = arg.to_string_lossy();
    let bytes = text.as_bytes();
    let slots = bytes
        .len()
        .checked_add(15)
        .map(|n| n / 8)
        .unwrap_or_else(|| unsafe { atr::atr_panic(b"argument too long".as_ptr(), 17) });
    let ptr = atr::atr_value_alloc(slots);
    unsafe {
        ptr.cast::<u64>().write(bytes.len() as u64);
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(8), bytes.len());
    }
    ptr
}
