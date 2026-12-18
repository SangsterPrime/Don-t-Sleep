//! Synchronous WinHTTP requests run only on the update worker.
use std::{ffi::c_void, io, ptr};
use windows_sys::{w, Win32::Networking::WinHttp::*};

struct Handle(*mut c_void);

impl Handle {
    fn new(raw: *mut c_void) -> io::Result<Self> {
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self(raw))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}

fn check(ok: i32) -> io::Result<()> {
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

pub fn get(host: &str, path: &str, limit: usize) -> io::Result<Vec<u8>> {
    let host: Vec<_> = host.encode_utf16().chain(Some(0)).collect();
    let path: Vec<_> = path.encode_utf16().chain(Some(0)).collect();
    unsafe {
        let session = Handle::new(WinHttpOpen(
            w!("Sangster-Beca"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        ))?;
        check(WinHttpSetTimeouts(session.0, 8000, 10000, 10000, 30000))?;
        let connection = Handle::new(WinHttpConnect(session.0, host.as_ptr(), 443, 0))?;
        // WinHTTP's default redirect policy rejects HTTPS-to-HTTP redirects.
        let request = Handle::new(WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            path.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        check(WinHttpSendRequest(
            request.0,
            ptr::null(),
            0,
            ptr::null(),
            0,
            0,
            0,
        ))?;
        check(WinHttpReceiveResponse(request.0, ptr::null_mut()))?;
        let mut status = 0u32;
        let mut size = std::mem::size_of_val(&status) as u32;
        check(WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            (&mut status as *mut u32).cast(),
            &mut size,
            ptr::null_mut(),
        ))?;
        if status != 200 {
            return Err(io::Error::other(format!(
                "GitHub respondió con HTTP {status}."
            )));
        }
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 16384];
        loop {
            let mut count = 0;
            check(WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut count,
            ))?;
            if count == 0 {
                break;
            }
            if bytes.len() + count as usize > limit {
                return Err(io::Error::other("El archivo supera el tamaño esperado."));
            }
            bytes.extend_from_slice(&buffer[..count as usize]);
        }
        Ok(bytes)
    }
}
