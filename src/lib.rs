//!Allow to use LVGL library with framebuffer. The library wires together lvgl-rs library and framebuffer library
//! 
//!The wiring is done according to https://docs.rs/embedded-graphics/0.7.1/embedded_graphics/draw_target/trait.DrawTarget.html
//! 
//!LVGL library site: https://docs.lvgl.io
//! 
//!framebuffer library site: http://roysten.github.io/rust-framebuffer/target/doc/framebuffer/index.html
//!
//!
//!# Example
//!To run the examples follow https://github.com/rafaelcaricio/lvgl-rs
//!```
//!use embedded_graphics_framebuffer::FrameBufferDisplay;
//!use std::error::Error;
//!use embedded_graphics::{
//!        pixelcolor::{Rgb888, RgbColor},
//!            prelude::*,
//!                primitives::{Circle, PrimitiveStyle},
//!};
//!
//!fn main() -> Result<(), Box<dyn Error>> {
//!    let mut display = FrameBufferDisplay::new();
//!    let circle = Circle::new(Point::new(190, 122), 230)
//!        .into_styled(PrimitiveStyle::with_stroke(Rgb888::GREEN, 10));
//!    circle.draw(&mut display)?;
//!    display.flush().unwrap();
//!    Ok(())
//!}
//!```
use core::convert::TryInto;
use embedded_graphics::{
    pixelcolor::{Rgb888, RgbColor},
    prelude::*,
};

use framebuffer::Framebuffer;

pub struct FrameBufferDisplay {
    framebuffer: Vec<u8>,
    iface: Framebuffer,
}

impl FrameBufferDisplay{
    // Send buffer to the display
    pub fn flush(&mut self) -> Result<(), ()> {
        self.iface.write_frame(&self.framebuffer);
        Ok(())
    }
}

impl DrawTarget for FrameBufferDisplay {
    type Color = Rgb888;
    type Error = core::convert::Infallible;

    // Map draw onto the frame buffer
    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let xres = self.iface.var_screen_info.xres;
        let yres = self.iface.var_screen_info.yres;
        let bytespp = self.iface.var_screen_info.bits_per_pixel / 8;

        for Pixel(coord, color) in pixels.into_iter() {
            let x: i32 = coord.x.try_into().unwrap();
            let y: i32 = coord.y.try_into().unwrap();
            if 0 <= x && x < xres as i32 && 0 <= y && y < yres as i32  {
                let index: u32 = (x as u32 + y as u32 * xres)*bytespp;
                self.framebuffer[index as usize] = color.b();
                self.framebuffer[index as usize + 1] = color.g();
                self.framebuffer[index as usize + 2] = color.r();
            }

        }

        Ok(())

    }
}

impl OriginDimensions for FrameBufferDisplay {
    fn size(&self) -> Size {
        Size::new(self.iface.var_screen_info.xres, self.iface.var_screen_info.yres)
    }
}

impl FrameBufferDisplay {
    pub fn new() -> FrameBufferDisplay {
        let iface = Framebuffer::new("/dev/fb0").unwrap();
        let mut var_info = iface.var_screen_info.clone();
        // FB_ACTIVATE_FORCE = 128: activate DRM modeset if CRTC is off/idle
        var_info.activate |= 128;
        let _ = Framebuffer::put_var_screeninfo(&iface.device, &var_info);

        let h = iface.var_screen_info.yres;
        let line_length = iface.fix_screen_info.line_length;

        FrameBufferDisplay {
            framebuffer: vec![0u8; (line_length * h) as usize],
            iface,
        }
    }
}

