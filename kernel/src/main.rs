#![no_std]
#![no_main]

mod font;

use bootloader_api::{BootInfo, BootloaderConfig};
use font::FONT;

const BOOTLOADER_CONFIG: BootloaderConfig = BootloaderConfig::new_default();

bootloader_api::entry_point!(main, config = &BOOTLOADER_CONFIG);

fn main(boot_info: &'static mut BootInfo) -> ! {
    let framebuffer = boot_info
        .framebuffer
        .as_mut()
        .expect("Framebuffer is required");

    let info = framebuffer.info();

    let width = info.width;
    let height = info.height;
    let stride = info.stride;
    let bytes_per_pixel = info.bytes_per_pixel;

    let frame_ptr = framebuffer.buffer_mut().as_mut_ptr();

    clear_screen(frame_ptr, width, height, bytes_per_pixel, stride);

    let message = "Hello World!";
    let start_x = 20;
    let start_y = 20;
    let color = 0xFFFFFF;

    draw_string(
        frame_ptr,
        message,
        start_x,
        start_y,
        width,
        height,
        bytes_per_pixel,
        stride,
        color,
    );

    loop {}
}

fn clear_screen(frame_ptr: *mut u8, width: usize, height: usize, bpp: usize, stride: usize) {
    unsafe {
        for y in 0..height {
            for x in 0..width {
                let offset = y * stride + x * bpp;
                let pixel_ptr = frame_ptr.add(offset);

                pixel_ptr.write(0);
                pixel_ptr.add(1).write(0);
                pixel_ptr.add(2).write(0);
            }
        }
    }
}

fn draw_string(
    frame_ptr: *mut u8,
    text: &str,
    mut x: usize,
    y: usize,
    width: usize,
    height: usize,
    bpp: usize,
    stride: usize,
    color: u32,
) {
    for byte in text.bytes() {
        if (32..=126).contains(&byte) {
            let char_index = (byte - 32) as usize;

            draw_char(
                frame_ptr,
                &FONT[char_index],
                x,
                y,
                width,
                height,
                bpp,
                stride,
                color,
            );

            x += 9;
        }
    }
}

fn draw_char(
    frame_ptr: *mut u8,
    char_bitmap: &[u8; 8],
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    bpp: usize,
    stride: usize,
    color: u32,
) {
    let r = ((color >> 16) & 0xFF) as u8;
    let g = ((color >> 8) & 0xFF) as u8;
    let b = (color & 0xFF) as u8;

    for (row_idx, row_data) in char_bitmap.iter().enumerate() {
        let py = y + row_idx;

        if py >= height {
            continue;
        }

        for col_idx in 0..8 {
            let px = x + col_idx;

            if px >= width {
                continue;
            }

            if (row_data >> (7 - col_idx)) & 1 == 1 {
                unsafe {
                    let offset = py * stride + px * bpp;
                    let pixel_ptr = frame_ptr.add(offset);

                    pixel_ptr.write(b);
                    pixel_ptr.add(1).write(g);
                    pixel_ptr.add(2).write(r);
                }
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
