/*
 * Copyright (c) 2026.
 *
 * This software is free software;
 *
 * You can redistribute it or modify it under terms of the MIT, Apache License or Zlib license
 */

use zune_core::bytestream::ZCursor;
use zune_core::colorspace::ColorSpace;
use zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

// A 227x170 baseline checkerboard sampled 4:1:1, one component a scan, with
// restart intervals that divide no scan's MCU count: each scan starts a full
// interval of its own, whatever the scan before had left (T.81 E.1.4).
const SCANS: &[u8] = include_bytes!("../../../test-images/jpeg/restart_scans_r0.jpg");
const RESTARTED_SCANS: [(usize, &[u8]); 3] = [
    (
        4,
        include_bytes!("../../../test-images/jpeg/restart_scans_r4.jpg")
    ),
    (
        7,
        include_bytes!("../../../test-images/jpeg/restart_scans_r7.jpg")
    ),
    (
        16,
        include_bytes!("../../../test-images/jpeg/restart_scans_r16.jpg")
    )
];

#[test]
fn each_scan_starts_a_whole_restart_interval() {
    for strict in [true, false] {
        for simd in [false, true] {
            let decode = |bytes| {
                let options = DecoderOptions::default()
                    .set_strict_mode(strict)
                    .set_use_unsafe(simd)
                    .jpeg_set_out_colorspace(ColorSpace::RGB);
                JpegDecoder::new_with_options(ZCursor::new(bytes), options).decode()
            };
            let expected = decode(SCANS).unwrap();
            for (interval, bytes) in RESTARTED_SCANS {
                let output = decode(bytes).unwrap();
                assert!(
                    output == expected,
                    "interval {interval}, strict {strict}, simd {simd}"
                );
            }
        }
    }
}
