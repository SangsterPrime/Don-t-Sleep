use super::lounge;
use super::motion::{Pose, CELL_H, CELL_W, COUNTS};
use std::{io, mem, ptr};
use windows_sys::Win32::{
    Foundation::{POINT, SIZE},
    Graphics::Gdi::*,
    UI::WindowsAndMessaging::*,
};

type Result<T> = std::result::Result<T, String>;

struct Pixels {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

fn decode(bytes: &[u8]) -> Result<Pixels> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err("El recurso de Beca debe ser RGBA de 8 bits.".into());
    }
    Ok(Pixels {
        width: info.width as usize,
        height: info.height as usize,
        data,
    })
}

// Each cached frame owns its DC and a top-down premultiplied BGRA bitmap.
pub struct Frame {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    pub size: SIZE,
}

impl Frame {
    fn new(src: &Pixels, x0: usize, y0: usize, w: usize, h: usize, dpi: u32) -> Result<Self> {
        let size = SIZE {
            cx: (w as u32 * dpi / 96).max(1) as i32,
            cy: (h as u32 * dpi / 96).max(1) as i32,
        };
        unsafe {
            let mut info: BITMAPINFO = mem::zeroed();
            info.bmiHeader.biSize = mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = size.cx;
            info.bmiHeader.biHeight = -size.cy;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let dc = CreateCompatibleDC(ptr::null_mut());
            if dc.is_null() {
                return Err(io::Error::last_os_error().to_string());
            }
            let mut bits = ptr::null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if bitmap.is_null() {
                let err = io::Error::last_os_error();
                DeleteDC(dc);
                return Err(err.to_string());
            }
            let previous = SelectObject(dc, bitmap);
            if previous.is_null() {
                let err = io::Error::last_os_error();
                DeleteObject(bitmap);
                DeleteDC(dc);
                return Err(err.to_string());
            }
            let dst = std::slice::from_raw_parts_mut(
                bits as *mut u8,
                size.cx as usize * size.cy as usize * 4,
            );
            for (i, pixel) in dst.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let x = x0 + (i % size.cx as usize) * w / size.cx as usize;
                let y = y0 + (i / size.cx as usize) * h / size.cy as usize;
                let j = (y * src.width + x) * 4;
                let rgba = &src.data[j..j + 4];
                // Discard nearly invisible antialiasing so the click target follows the drawing.
                let a = if rgba[3] < 24 { 0 } else { rgba[3] };
                for k in 0..3 {
                    pixel[k] = ((rgba[2 - k] as u16 * a as u16 + 127) / 255) as u8;
                }
                pixel[3] = a;
            }
            Ok(Self {
                dc,
                bitmap,
                previous,
                size,
            })
        }
    }

    pub fn paint(&self, window: windows_sys::Win32::Foundation::HWND, dest: POINT) -> Result<()> {
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let ok = unsafe {
            UpdateLayeredWindow(
                window,
                ptr::null_mut(),
                &dest,
                &self.size,
                self.dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error().to_string());
        }
        Ok(())
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

pub struct Art {
    intro: Vec<Frame>,
    lounge: Vec<Frame>,
    rows: Vec<Vec<Frame>>,
}

impl Art {
    pub fn load(dpi: u32) -> Result<Self> {
        let sheet = decode(include_bytes!("../../assets/beca.png"))?;
        let greeting = decode(include_bytes!("../../assets/greeting.png"))?;
        let (width, height) = (224, 210);
        if greeting.width != width * 3 || greeting.height != height * 2 {
            return Err("Dimensiones del saludo incorrectas.".into());
        }
        let mut intro = Vec::with_capacity(9);
        for i in 0..6 {
            let x = (i % 3) * width;
            let y = (i / 3) * height;
            intro.push(Frame::new(&greeting, x, y, width, height, dpi)?);
        }
        for percent in [87, 66, 48] {
            intro.push(Frame::new(
                &greeting,
                0,
                0,
                width,
                height,
                dpi * percent / 100,
            )?);
        }
        if sheet.width != 8 * CELL_W || sheet.height != COUNTS.len() * CELL_H {
            return Err("Dimensiones de animación incorrectas.".into());
        }
        let mut rows = Vec::new();
        for (row, count) in COUNTS.iter().enumerate() {
            let mut frames = Vec::new();
            for col in 0..*count {
                frames.push(Frame::new(
                    &sheet,
                    col * CELL_W,
                    row * CELL_H,
                    CELL_W,
                    CELL_H,
                    dpi,
                )?);
            }
            rows.push(frames);
        }
        let game = decode(include_bytes!("../../assets/lounge.png"))?;
        if game.width != lounge::WIDTH * lounge::COLUMNS
            || game.height != lounge::HEIGHT * (lounge::FRAMES / lounge::COLUMNS)
        {
            return Err("Dimensiones de la animación del puff incorrectas.".into());
        }
        let mut lounge = Vec::with_capacity(lounge::FRAMES);
        for i in 0..lounge::FRAMES {
            let x = (i % lounge::COLUMNS) * lounge::WIDTH;
            let y = (i / lounge::COLUMNS) * lounge::HEIGHT;
            lounge.push(Frame::new(&game, x, y, lounge::WIDTH, lounge::HEIGHT, dpi)?);
        }
        Ok(Self {
            lounge,
            intro,
            rows,
        })
    }

    pub fn frame(&self, pose: Pose) -> &Frame {
        match pose {
            Pose::Greeting(index) => &self.intro[index],
            Pose::Lounge(index) => &self.lounge[index],
            Pose::Sprite { row, column } => &self.rows[row][column],
        }
    }
}
