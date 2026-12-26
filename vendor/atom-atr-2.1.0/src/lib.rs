use std::alloc::{Layout, alloc, dealloc};
use std::io::{self, Write};

pub const ABI_VERSION: u32 = 1;

#[unsafe(no_mangle)]
pub extern "C" fn atr_abi_version() -> u32 {
    ABI_VERSION
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_alloc(size: usize, align: usize) -> *mut u8 {
    match Layout::from_size_align(size.max(1), align) {
        Ok(layout) => unsafe { alloc(layout) },
        Err(_) => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atr_free(ptr: *mut u8, size: usize, align: usize) {
    if !ptr.is_null()
        && let Ok(layout) = Layout::from_size_align(size.max(1), align)
    {
        unsafe { dealloc(ptr, layout) };
    }
}

pub fn write_text(text: &str, newline: bool) -> i32 {
    let mut out = io::stdout().lock();
    if out.write_all(text.as_bytes()).is_err() || newline && out.write_all(b"\n").is_err() {
        return -1;
    }
    if out.flush().is_err() {
        return -1;
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atr_print(ptr: *const u8, len: usize, newline: i32) -> i32 {
    if ptr.is_null() && len != 0 {
        return -1;
    }
    let bytes = if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let mut out = io::stdout().lock();
    if out.write_all(bytes).is_err() || newline != 0 && out.write_all(b"\n").is_err() {
        return -1;
    }
    if out.flush().is_err() {
        return -1;
    }
    0
}

static INITIALIZED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[unsafe(no_mangle)]
pub extern "C" fn atr_init() -> i32 {
    INITIALIZED.store(true, std::sync::atomic::Ordering::Release);
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_shutdown(code: i32) -> ! {
    INITIALIZED.store(false, std::sync::atomic::Ordering::Release);
    std::process::exit(code)
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_exit(code: i32) -> ! {
    std::process::exit(code)
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_argc() -> usize {
    std::env::args_os().count()
}

fn divide(a: i32, b: i32, rem: bool) -> i32 {
    if b == 0 {
        eprintln!("Atom runtime error: division by zero");
        std::process::exit(255);
    }
    if rem {
        a.wrapping_rem(b)
    } else {
        a.wrapping_div(b)
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_div(a: i32, b: i32) -> i32 {
    divide(a, b, false)
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_rem(a: i32, b: i32) -> i32 {
    divide(a, b, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_respects_layout() {
        let p = atr_alloc(32, 16);
        assert!(!p.is_null());
        assert_eq!(p as usize % 16, 0);
        unsafe {
            std::ptr::write_bytes(p, 42, 32);
            assert_eq!(*p, 42);
            atr_free(p, 32, 16);
        }
    }

    #[test]
    fn rejects_invalid_alignment() {
        assert!(atr_alloc(4, 3).is_null());
    }

    #[test]
    fn division_wraps_overflow() {
        assert_eq!(atr_div(i32::MIN, -1), i32::MIN);
        assert_eq!(atr_rem(i32::MIN, -1), 0);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_calloc(count: usize, size: usize, align: usize) -> *mut u8 {
    let Some(total) = count.checked_mul(size) else {
        return std::ptr::null_mut();
    };
    let Ok(layout) = Layout::from_size_align(total.max(1), align) else {
        return std::ptr::null_mut();
    };
    unsafe { std::alloc::alloc_zeroed(layout) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atr_realloc(
    ptr: *mut u8,
    old: usize,
    new: usize,
    align: usize,
) -> *mut u8 {
    let Ok(layout) = Layout::from_size_align(old.max(1), align) else {
        return std::ptr::null_mut();
    };
    if ptr.is_null() || Layout::from_size_align(new.max(1), align).is_err() {
        return std::ptr::null_mut();
    }
    unsafe { std::alloc::realloc(ptr, layout, new.max(1)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atr_write(fd: i32, ptr: *const u8, len: usize) -> isize {
    if ptr.is_null() && len != 0 {
        return -1;
    }
    let bytes = if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(ptr, len) }
    };
    let result = match fd {
        1 => io::stdout().write(bytes),
        2 => io::stderr().write(bytes),
        _ => return -1,
    };
    result.map(|n| n as isize).unwrap_or(-1)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atr_read(fd: i32, ptr: *mut u8, len: usize) -> isize {
    use std::io::Read;
    if fd != 0 || ptr.is_null() && len != 0 {
        return -1;
    }
    if len == 0 {
        return 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts_mut(ptr, len) };
    io::stdin().read(bytes).map(|n| n as isize).unwrap_or(-1)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn atr_panic(ptr: *const u8, len: usize) -> ! {
    if !ptr.is_null() && len != 0 {
        let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
        let _ = io::stderr().write_all(bytes);
        let _ = io::stderr().write_all(b"\n");
    }
    std::process::exit(255)
}

static VALUES: std::sync::Mutex<Vec<(usize, usize)>> = std::sync::Mutex::new(Vec::new());

#[unsafe(no_mangle)]
pub extern "C" fn atr_value_alloc(slots: usize) -> *mut u8 {
    let Some(size) = slots.checked_mul(8) else {
        atr_fail(b"allocation overflow")
    };
    let ptr = atr_alloc(size, 8);
    if ptr.is_null() {
        atr_fail(b"allocation failed");
    }
    VALUES.lock().unwrap().push((ptr as usize, size));
    ptr
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_value_clear() -> i32 {
    for (ptr, size) in VALUES.lock().unwrap().drain(..) {
        unsafe { atr_free(ptr as *mut u8, size, 8) };
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn atr_index(index: i32, length: usize) -> usize {
    if index < 0 || index as usize >= length {
        atr_fail(b"index out of bounds");
    }
    index as usize
}

fn atr_fail(message: &[u8]) -> ! {
    let _ = io::stderr().write_all(b"Atom runtime error: ");
    let _ = io::stderr().write_all(message);
    let _ = io::stderr().write_all(b"\n");
    std::process::exit(255)
}

#[cfg(test)]
mod value_tests {
    use super::*;

    #[test]
    fn tracks_value_storage() {
        let ptr = atr_value_alloc(3);
        assert!(!ptr.is_null());
        assert_eq!(ptr as usize % 8, 0);
        assert_eq!(atr_value_clear(), 0);
    }

    #[test]
    fn reports_abi_version() {
        assert_eq!(atr_abi_version(), ABI_VERSION);
    }

    #[test]
    fn zeroed_allocation() {
        let ptr = atr_calloc(4, 8, 8);
        assert!(!ptr.is_null());
        unsafe {
            assert!(std::slice::from_raw_parts(ptr, 32).iter().all(|b| *b == 0));
            atr_free(ptr, 32, 8);
        }
    }
}
