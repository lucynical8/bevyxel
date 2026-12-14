use bevy::prelude::*;

pub fn cast(
    org: Vec3,
    dir: Vec3,
    reach: f32,
    solid: impl Fn(IVec3) -> bool,
) -> Option<(IVec3, IVec3)> {
    let dir = dir.normalize();
    let mut cell = org.floor().as_ivec3();
    let mut norm = IVec3::ZERO;
    let mut tmax = Vec3::INFINITY;
    let step = dir.signum().as_ivec3();
    let tdelta = dir.recip().abs();
    for i in 0..3 {
        if dir[i] != 0.0 {
            let edge = cell[i] + step[i].max(0);
            tmax[i] = (edge as f32 - org[i]) / dir[i];
        }
    }
    loop {
        if solid(cell) {
            return Some((cell, norm));
        }
        let ax = if tmax.x < tmax.y && tmax.x < tmax.z {
            0
        } else if tmax.y < tmax.z {
            1
        } else {
            2
        };
        if tmax[ax] > reach {
            return None;
        }
        cell[ax] += step[ax];
        tmax[ax] += tdelta[ax];
        norm = IVec3::ZERO;
        norm[ax] = -step[ax];
    }
}
