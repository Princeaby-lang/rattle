// SPDX-License-Identifier: Apache-2.0

//! Each ball hangs from its own thread. One CPU core is plenty.

use crate::tools::props::{at, paint, rgb};
use crate::tools::random::Random;
use optics::{Camera, Scene, Sun};

pub fn scene(width: u16, height: u16, count: i16) -> Scene {
    let gold = paint(240, 92, 15).gloss(90).glow(1, 0, 0);
    let silk = paint(135, 102, 68);
    let slate = paint(6, 14, 38).gloss(125);
    let softbox = paint(0, 0, 0).glow(80, 105, 180);
    let mut things = vec![
        slate.block(-32000..32000, -4200..-3800, -32000..20000),
        softbox.block(-16000..-6500, 8000..14000, 12000..12500),
    ];
    for i in 0..count {
        let x = (2 * i + 1 - count) * (8000 / count);
        let y = if i % 2 == 0 { -300 } else { 300 };
        things.push(silk.pillar(x, y..6000, 0, 24));
        things.push(gold.ball(at(x, y, 0), 6000 / count));
    }
    Scene {
        things,
        sun: Sun {
            center: at(-17000, 27000, 8000),
            radius: 6500,
            color: rgb(110, 90, 72),
        },
        sky: rgb(0, 1, 3),
        camera: Camera {
            eye: at(0, 1000, 24000),
            corner: at(-8000, 3500, -24000),
            right: at(16000, 0, 0),
            down: at(0, -9000, 0),
        },
        width,
        height,
        noise: Random(284).throws(),
    }
}
