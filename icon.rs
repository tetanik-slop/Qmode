fn main() {
    let q: [u16; 16] = [
        0b0000000000000000,
        0b0111111111111000,
        0b0111111111111000,
        0b0110000000011000,
        0b0110000000011000,
        0b0110000000011000,
        0b0110000000011000,
        0b0110000000011000,
        0b0110000000011000,
        0b0110000001100000,
        0b0110000001110000,
        0b0111111110111000,
        0b0111111110011100,
        0b0000000000001100,
        0b0000000000000000,
        0b0000000000000000,
    ];
    let sizes = [16usize, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    let mut data = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut body = Vec::new();
    for n in sizes {
        let mut frame = Vec::new();
        let stride = (n + 31) / 32 * 4;
        for v in [40, n, 2 * n, 0x200001, 0, n * n * 4, 0, 0, 0, 0] {
            frame.extend((v as u32).to_le_bytes())
        }
        let mut mask = vec![0; stride * n];
        let pixel =
            |x: usize, y: usize| q[(2 * y + 1) * 8 / n] & (32768 >> ((2 * x + 1) * 8 / n)) != 0;
        for y in (0..n).rev() {
            for x in 0..n {
                let edge = (y.saturating_sub(1)..=(y + 1).min(n - 1))
                    .any(|b| (x.saturating_sub(1)..=(x + 1).min(n - 1)).any(|a| pixel(a, b)));
                if pixel(x, y) {
                    frame.extend([250, 250, 250, 255])
                } else if edge {
                    frame.extend([20, 20, 20, 255])
                } else {
                    frame.extend([0; 4]);
                    mask[(n - 1 - y) * stride + x / 8] |= 128 >> (x % 8)
                }
            }
        }
        if n >= 64 {
            // Store the large frames as lossless RGBA PNGs. The palette is grayscale,
            // so BGRA and RGBA are identical. DIB rows run bottom to top.
            let mut pixels = Vec::with_capacity(n * n * 4);
            for row in frame[40..].chunks_exact(n * 4).rev() {
                pixels.extend_from_slice(row);
            }
            frame.clear();
            let mut encoder = png::Encoder::new(&mut frame, n as u32, n as u32);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.set_compression(png::Compression::Best);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&pixels).unwrap();
            writer.finish().unwrap();
        } else {
            frame.extend(mask);
        }
        data.extend([n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
        data.extend((frame.len() as u32).to_le_bytes());
        data.extend(((6 + 16 * sizes.len() + body.len()) as u32).to_le_bytes());
        body.extend(frame);
    }
    data.extend(body);
    std::fs::write("QMode.ico", data).unwrap();
}
