#![no_std]
#![no_main]

use bootloader_api::{entry_point, info::FrameBufferInfo, BootInfo};
use core::panic::PanicInfo;

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        let info = framebuffer.info();
        let buffer = framebuffer.buffer_mut();
        draw_pixel(buffer, info, 20, 20, [0xff, 0xff, 0xff, 0x00]);
    }

    loop {}
}

fn draw_pixel(buffer: &mut [u8], info: FrameBufferInfo, x: usize, y: usize, rgba: [u8; 4]) {
    let bytes_per_pixel = info.bytes_per_pixel;
    let stride = info.stride;
    let offset = (y * stride + x) * bytes_per_pixel;

    if offset + bytes_per_pixel <= buffer.len() {
        let px = &mut buffer[offset..offset + bytes_per_pixel];
        let n = core::cmp::min(bytes_per_pixel, rgba.len());
        px[..n].copy_from_slice(&rgba[..n]);
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
