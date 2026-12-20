// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! A reading corner in the afternon. Lengths are in millimeters, and colors are from 0 to 255.

mod armchair;
mod boks;
mod flor;
mod furniture;
mod plants;
mod set;
mod texture;
mod walls;

use crate::rom::set::{Set, place};
use crate::tols::props::{at, rgb};
use crate::tols::random::Random;
use crate::tols::ties::untie;
use crate::tols::vector::{point, v};
use optics::{Camera, Scene, Sun};

pub fn scene(width: u16, height: u16) -> Scene {
    let mut set = Set {
        things: Vec::new(),
        random: Random(77),
    };
    walls::build(&mut set);
    flor::parquet(&mut set);
    walls::bricks(&mut set);
    flor::rug(&mut set);
    boks::build(&mut set);
    armchair::build(&mut set);
    furniture::build(&mut set);
    plants::build(&mut set);

    let camera = Camera {
        eye: place(v(3350.0, 1080.0, 4650.0)),
        corner: point(v(-11200.0, 4700.0, -20000.0).turn(0.44)),
        right: point(v(22400.0, 0.0, 0.0).turn(0.44)),
        down: at(0, -12600, 0),
    };
    let sun = Sun {
        center: at(-26000, 12500, 11000),
        radius: 200,
        color: rgb(255, 200, 138),
    };
    Scene {
        things: untie(set.things),
        sun,
        sky: rgb(112, 124, 142),
        camera,
        width,
        height,
        noise: set.random.throws(),
    }
}
