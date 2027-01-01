// sys/Graphics_linesAndAreas.cpp, v_button. (C) 1992-2026 Paul Boersma. GPL-3.0-or-later.
use super::{Bitmap, Rect, Res};

#[cfg(not(windows))]
impl Bitmap {
    pub(crate) fn button(&mut self, _bounds: Rect) -> Res {
        crate::throw("Windows GDI required for graphics buttons")
    }
}

#[cfg(windows)]
mod gdi {
    use super::*;
    use crate::throw;
    use std::ffi::c_void;
    use std::ptr::null_mut;

    type Handle = isize;
    const EDGE_RAISED: u32 = 0x0005;
    const BF_RECT: u32 = 0x000f;
    const NULL_PEN: i32 = 8;
    const BUTTON_FACE: u32 = 191 | (191 << 8) | (165 << 16);
    const R2_XORPEN: i32 = 7;

    #[repr(C)]
    struct DeviceRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bits: u16,
        compression: u32,
        image_size: u32,
        x_pixels_per_metre: i32,
        y_pixels_per_metre: i32,
        used_colours: u32,
        important_colours: u32,
    }

    #[link(name = "gdi32", kind = "raw-dylib")]
    extern "system" {
        fn CreateCompatibleDC(dc: Handle) -> Handle;
        fn DeleteDC(dc: Handle) -> i32;
        fn CreateDIBSection(
            dc: Handle, info: *const BitmapInfoHeader, usage: u32, bits: *mut *mut c_void,
            section: Handle, offset: u32,
        ) -> Handle;
        fn CreateSolidBrush(colour: u32) -> Handle;
        fn GetStockObject(object: i32) -> Handle;
        fn SelectObject(dc: Handle, object: Handle) -> Handle;
        fn SetROP2(dc: Handle, mode: i32) -> i32;
        fn Rectangle(dc: Handle, left: i32, top: i32, right: i32, bottom: i32) -> i32;
        fn GdiFlush() -> i32;
        fn DeleteObject(object: Handle) -> i32;
    }

    #[link(name = "user32", kind = "raw-dylib")]
    extern "system" {
        fn DrawEdge(dc: Handle, rect: *mut DeviceRect, edge: u32, flags: u32) -> i32;
    }

    struct ButtonSurface {
        dc: Handle,
        bitmap: Handle,
        brush: Handle,
    }

    impl Drop for ButtonSurface {
        fn drop(&mut self) {
            unsafe {
                // Al liberar el DC, el bitmap y el pincel quedan deseleccionados.
                DeleteDC(self.dc);
                if self.bitmap != 0 {
                    DeleteObject(self.bitmap);
                }
                if self.brush != 0 {
                    DeleteObject(self.brush);
                }
            }
        }
    }

    impl ButtonSurface {
        fn select(&self, object: Handle) -> Res {
            if object == 0 || matches!(unsafe { SelectObject(self.dc, object) }, 0 | -1) {
                return throw("Cannot select the GDI graphics button object");
            }
            Ok(())
        }
    }

    impl Bitmap {
        pub(crate) fn button(&mut self, [left, right, top, bottom]: Rect) -> Res {
            let edge = [left, top, right, bottom].map(|x| x as i32);
            let face = [left + 1., top + 1., right - 1., bottom - 1.].map(|x| x as i32);
            // DrawEdge puede dibujar dos píxeles fuera de un botón de tamaño cero.
            let x1 = edge[0].saturating_sub(2).clamp(0, self.w as i32);
            let y1 = edge[1].saturating_sub(2).clamp(0, self.h as i32);
            let x2 = edge[2].saturating_add(2).clamp(0, self.w as i32);
            let y2 = edge[3].saturating_add(2).clamp(0, self.h as i32);
            let (width, height) = (x2 - x1, y2 - y1);
            if width <= 0 || height <= 0 {
                return Ok(());
            }
            let dc = unsafe { CreateCompatibleDC(0) };
            if dc == 0 {
                return throw("Cannot create the GDI graphics button context");
            }
            let mut surface = ButtonSurface { dc, bitmap: 0, brush: 0 };
            let info = BitmapInfoHeader {
                size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                width,
                height: -height,
                planes: 1,
                bits: 32,
                compression: 0,
                image_size: 0,
                x_pixels_per_metre: 0,
                y_pixels_per_metre: 0,
                used_colours: 0,
                important_colours: 0,
            };
            let mut bits = null_mut();
            surface.bitmap = unsafe { CreateDIBSection(dc, &info, 0, &mut bits, 0, 0) };
            if bits.is_null() {
                return throw("Cannot allocate the GDI graphics button bitmap");
            }
            surface.select(surface.bitmap)?;
            surface.brush = unsafe { CreateSolidBrush(BUTTON_FACE) };
            if surface.brush == 0 {
                return throw("Cannot create the GDI graphics button brush");
            }
            if self.xor && unsafe { SetROP2(dc, R2_XORPEN) } == 0 {
                return throw("Cannot set the GDI graphics button drawing mode");
            }

            let stride = width as usize * 4;
            let data = bits.cast::<u8>();
            // El DIB mantiene vivo el puntero y tiene filas de arriba abajo en formato BGRX.
            // Ninguna llamada de GDI accede a estos píxeles durante la copia inicial.
            {
                unsafe { data.write_bytes(0, stride * height as usize) };
                let dib = unsafe { std::slice::from_raw_parts_mut(data, stride * height as usize) };
                for (y, row) in dib.chunks_exact_mut(stride).enumerate() {
                    let offset = 3 * ((y1 as usize + y) * self.w + x1 as usize);
                    let rgb = &self.data[offset..offset + width as usize * 3];
                    for (bgrx, rgb) in row.chunks_exact_mut(4).zip(rgb.chunks_exact(3)) {
                        bgrx.copy_from_slice(&[rgb[2], rgb[1], rgb[0], 0]);
                    }
                }
            }

            let [left, top, right, bottom] = edge;
            {
                let mut rect = DeviceRect {
                    left: left.saturating_sub(x1), top: top.saturating_sub(y1),
                    right: right.saturating_sub(x1), bottom: bottom.saturating_sub(y1),
                };
                if unsafe { DrawEdge(dc, &mut rect, EDGE_RAISED, BF_RECT) } == 0 {
                    return throw("Cannot draw the GDI graphics button edge");
                }
            }
            let [left, top, right, bottom] = face;
            if left != right && top != bottom {
                surface.select(unsafe { GetStockObject(NULL_PEN) })?;
                surface.select(surface.brush)?;
                if unsafe {
                    Rectangle(dc, left.saturating_sub(x1), top.saturating_sub(y1),
                              right.saturating_sub(x1), bottom.saturating_sub(y1))
                } == 0 {
                    return throw("Cannot draw the GDI graphics button face");
                }
            }
            if unsafe { GdiFlush() } == 0 {
                return throw("Cannot finish the GDI graphics button");
            }

            // GdiFlush terminó el dibujo y el DIB sigue vivo durante la copia de vuelta.
            let dib = unsafe { std::slice::from_raw_parts(data, stride * height as usize) };
            for (y, row) in dib.chunks_exact(stride).enumerate() {
                let offset = 3 * ((y1 as usize + y) * self.w + x1 as usize);
                let rgb = &mut self.data[offset..offset + width as usize * 3];
                for (bgrx, rgb) in row.chunks_exact(4).zip(rgb.chunks_exact_mut(3)) {
                    rgb.copy_from_slice(&[bgrx[2], bgrx[1], bgrx[0]]);
                }
            }
            Ok(())
        }
    }

    #[cfg(test)]
    #[test]
    fn button_face_uses_praat_brush_and_keeps_pixels_outside() {
        let mut bitmap = Bitmap::new(16, 16).unwrap();
        bitmap.plot(0, 0, [0., 0., 1.], 1.);
        bitmap.plot(2, 2, [1., 0., 0.], 1.);
        bitmap.plot(8, 8, [1., 0., 0.], 1.);
        bitmap.button([3.75, 12.75, 3.75, 12.75]).unwrap();

        assert_eq!(&bitmap.data[..3], &[0, 0, 255]);
        let outside = 3 * (2 * 16 + 2);
        assert_eq!(&bitmap.data[outside..outside + 3], &[255, 0, 0]);
        let middle = 3 * (8 * 16 + 8);
        assert_eq!(&bitmap.data[middle..middle + 3], &[191, 191, 165]);
    }
}
