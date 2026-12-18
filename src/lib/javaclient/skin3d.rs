//! Software 3D player renderer for the Skins page.
//!
//! The Minecraft player model (head + body + arms + legs, each with an
//! optional overlay layer) is rasterized to an RGBA buffer with the selected
//! 64x64 skin texture applied: painter's-algorithm box rendering,
//! nearest-neighbour sampling and directional face shading. The buffer is
//! wrapped in a GPUI `RenderImage` and shown through `img()`, giving a real
//! 3D player preview that reflects any skin PNG.
//!
//! Coordinate system: 1 unit = 1 Minecraft skin pixel. Y is up, the origin is
//! between the feet, and the player faces +Z.

use std::path::Path;
use std::sync::Arc;

use gpui_kit::*;

use super::skins::SkinPreset;

// ─── Skin texture ──────────────────────────────────────────────────────────

/// A decoded skin: RGBA pixels plus dimensions.
pub(super) struct SkinTexture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<[u8; 4]>,
}

impl SkinTexture {
    fn blank_64() -> Self {
        Self {
            width: 64,
            height: 64,
            pixels: vec![[0, 0, 0, 0]; 64 * 64],
        }
    }

    #[inline]
    fn put(&mut self, x: u32, y: u32, rgba: [u8; 4]) {
        if x < 64 && y < 64 {
            self.pixels[(y * 64 + x) as usize] = rgba;
        }
    }

    #[inline]
    fn sample(&self, u: f32, v: f32) -> [u8; 4] {
        let x = (u.round() as i64).clamp(0, self.width as i64 - 1) as usize;
        let y = (v.round() as i64).clamp(0, self.height as i64 - 1) as usize;
        self.pixels[y * self.width as usize + x]
    }

    /// Decode a skin PNG (64x64 or legacy 64x32). Legacy skins are upgraded
    /// by mirroring the right limbs into the left-limb slots.
    pub fn from_png(path: &Path) -> Option<Self> {
        let img = image::ImageReader::open(path).ok()?.decode().ok()?;
        let rgba = img.to_rgba8();
        let (w, h) = rgba.dimensions();
        if w != 64 || !(h == 32 || h == 64) {
            return None;
        }
        let mut tex = Self {
            width: 64,
            height: 64,
            pixels: vec![[0, 0, 0, 0]; 64 * 64],
        };
        // Copy the shared top half (head + hat + body + right arm + right leg
        // sit at identical coordinates in both layouts).
        for y in 0..32u32 {
            for x in 0..64u32 {
                tex.pixels[(y * 64 + x) as usize] = rgba.get_pixel(x, y).0;
            }
        }
        if h == 32 {
            // right arm faces: top, bottom, right, front, left, back
            tex.mirror_limb(
                [(44, 16, 4, 4), (48, 16, 4, 4), (40, 20, 4, 12), (44, 20, 4, 12), (48, 20, 4, 12), (52, 20, 4, 12)],
                // left arm faces
                [(36, 48, 4, 4), (40, 48, 4, 4), (40, 52, 4, 12), (36, 52, 4, 12), (32, 52, 4, 12), (44, 52, 4, 12)],
            );
            tex.mirror_limb(
                // right leg faces
                [(4, 16, 4, 4), (8, 16, 4, 4), (0, 20, 4, 12), (4, 20, 4, 12), (8, 20, 4, 12), (12, 20, 4, 12)],
                // left leg faces
                [(20, 48, 4, 4), (24, 48, 4, 4), (24, 52, 4, 12), (20, 52, 4, 12), (16, 52, 4, 12), (28, 52, 4, 12)],
            );
        }
        Some(tex)
    }

    /// Copy a right limb's six faces into the left limb's slots, each
    /// rectangle mirrored horizontally (the standard 64x32 -> 64x64 upgrade).
    fn mirror_limb(
        &mut self,
        right: [(u32, u32, u32, u32); 6],
        left: [(u32, u32, u32, u32); 6],
    ) {
        for (src, dst) in right.iter().zip(left.iter()) {
            let (sx, sy, sw, sh) = *src;
            let (dx, dy, _, _) = *dst;
            for row in 0..sh {
                for col in 0..sw {
                    let s = self.pixels[((sy + row) * 64 + sx + col) as usize];
                    self.pixels[((dy + row) * 64 + dx + sw - 1 - col) as usize] = s;
                }
            }
        }
    }

    /// Approximate a 64x64 skin built from a default preset palette, so the
    /// stock avatars (Steve, Alex, …) render through the same 3D pipeline.
    pub fn from_preset(p: &SkinPreset) -> Self {
        let mut t = Self::blank_64();
        let hair = hex(p.hair);
        let skin = hex(p.skin);
        let shirt = hex(p.shirt);
        let pants = hex(p.pants);
        let shoes = hex(p.shoes);
        let iris = hex(0x252A56);
        let white = [255, 255, 255, 255];
        let mouth = [
            (p.skin >> 16 & 0xFF).saturating_sub(40) as u8,
            (p.skin >> 8 & 0xFF).saturating_sub(30) as u8,
            (p.skin & 0xFF).saturating_sub(30) as u8,
            255,
        ];

        // Head sides: hair band on top, skin below. All four sides.
        for (x0, y0) in [(0u32, 8u32), (16, 8), (24, 8), (8, 8)] {
            for y in 0..8u32 {
                for x in 0..8u32 {
                    let px = if y < 2 { hair } else { skin };
                    t.put(x0 + x, y0 + y, px);
                }
            }
        }
        // Face details on the front rect (8,8).
        t.put(8 + 1, 8 + 4, white);
        t.put(8 + 2, 8 + 4, iris);
        t.put(8 + 5, 8 + 4, iris);
        t.put(8 + 6, 8 + 4, white);
        t.put(8 + 3, 8 + 5, mouth);
        t.put(8 + 4, 8 + 5, mouth);
        t.put(8 + 3, 8 + 6, mouth);
        t.put(8 + 4, 8 + 6, mouth);
        // Head top = hair, bottom = skin.
        for x in 0..8u32 {
            for y in 0..8u32 {
                t.put(8 + x, y, hair);
                t.put(16 + x, y, skin);
            }
        }

        // Body: shirt all faces, pants bottom face.
        let fill = |t: &mut Self, x0: u32, y0: u32, w: u32, h: u32, px: [u8; 4]| {
            for y in 0..h {
                for x in 0..w {
                    t.put(x0 + x, y0 + y, px);
                }
            }
        };
        fill(&mut t, 20, 20, 8, 12, shirt); // front
        fill(&mut t, 32, 20, 8, 12, shirt); // back
        fill(&mut t, 16, 20, 4, 12, shirt); // right
        fill(&mut t, 24, 20, 4, 12, shirt); // left
        fill(&mut t, 20, 16, 8, 4, shirt); // top
        fill(&mut t, 28, 16, 8, 4, pants); // bottom
        // Accent stripe on the chest.
        for x in 0..4u32 {
            t.put(22 + x, 21, hex(p.accent));
        }

        // Arms: short sleeve, skin below, hand on the bottom face.
        let arm = |t: &mut Self, x0: u32, y0: u32| {
            for y in 0..12u32 {
                for x in 0..4u32 {
                    let px = if y < 3 { shirt } else { skin };
                    t.put(x0 + x, y0 + y, px);
                }
            }
        };
        arm(&mut t, 40, 20);
        arm(&mut t, 44, 20);
        arm(&mut t, 48, 20);
        arm(&mut t, 52, 20);
        arm(&mut t, 32, 52);
        arm(&mut t, 36, 52);
        arm(&mut t, 40, 52);
        arm(&mut t, 44, 52);
        for x in 0..4u32 {
            for y in 0..4u32 {
                t.put(44 + x, 16 + y, shirt); // right arm top
                t.put(48 + x, 16 + y, skin); // right arm bottom (hand)
                t.put(36 + x, 48 + y, shirt); // left arm top
                t.put(40 + x, 48 + y, skin); // left arm bottom (hand)
            }
        }

        // Legs: pants with shoes on the bottom rows and bottom face.
        let leg = |t: &mut Self, x0: u32, y0: u32| {
            for y in 0..12u32 {
                for x in 0..4u32 {
                    let px = if y >= 10 { shoes } else { pants };
                    t.put(x0 + x, y0 + y, px);
                }
            }
        };
        leg(&mut t, 0, 20);
        leg(&mut t, 4, 20);
        leg(&mut t, 8, 20);
        leg(&mut t, 12, 20);
        leg(&mut t, 16, 52);
        leg(&mut t, 20, 52);
        leg(&mut t, 24, 52);
        leg(&mut t, 28, 52);
        for x in 0..4u32 {
            for y in 0..4u32 {
                t.put(4 + x, 16 + y, pants); // right leg top
                t.put(8 + x, 16 + y, shoes); // right leg bottom
                t.put(20 + x, 48 + y, pants); // left leg top
                t.put(24 + x, 48 + y, shoes); // left leg bottom
            }
        }
        t
    }
}

fn hex(c: u32) -> [u8; 4] {
    [
        ((c >> 16) & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        (c & 0xFF) as u8,
        255,
    ]
}

// ─── Player model ───────────────────────────────────────────────────────────

/// Where a face's texture rectangle sits on the 64x64 skin.
struct FaceUv {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

struct BoxDef {
    /// Corner (min) in player units, Y up, player faces +Z.
    origin: [f32; 3],
    size: [f32; 3],
    inflate: f32,
    /// Face rect order: right (x-), left (x+), top (y+), bottom (y-),
    /// front (z+), back (z-).
    uv: [FaceUv; 6],
}

const fn uv(x: u32, y: u32, w: u32, h: u32) -> FaceUv {
    FaceUv { x, y, w, h }
}

/// The 1.8+ 64x64 player boxes: base layers then overlay layers.
const PLAYER_BOXES: [BoxDef; 12] = [
    // Head
    BoxDef { origin: [-4.0, 24.0, -4.0], size: [8.0, 8.0, 8.0], inflate: 0.0, uv: [
        uv(0, 8, 8, 8), uv(16, 8, 8, 8), uv(8, 0, 8, 8), uv(16, 0, 8, 8), uv(8, 8, 8, 8), uv(24, 8, 8, 8),
    ]},
    // Hat overlay
    BoxDef { origin: [-4.0, 24.0, -4.0], size: [8.0, 8.0, 8.0], inflate: 0.5, uv: [
        uv(32, 8, 8, 8), uv(48, 8, 8, 8), uv(40, 0, 8, 8), uv(48, 0, 8, 8), uv(40, 8, 8, 8), uv(56, 8, 8, 8),
    ]},
    // Body
    BoxDef { origin: [-4.0, 12.0, -2.0], size: [8.0, 12.0, 4.0], inflate: 0.0, uv: [
        uv(16, 20, 4, 12), uv(24, 20, 4, 12), uv(20, 16, 8, 4), uv(28, 16, 8, 4), uv(20, 20, 8, 12), uv(32, 20, 8, 12),
    ]},
    // Jacket overlay
    BoxDef { origin: [-4.0, 12.0, -2.0], size: [8.0, 12.0, 4.0], inflate: 0.25, uv: [
        uv(16, 36, 4, 12), uv(24, 36, 4, 12), uv(20, 32, 8, 4), uv(28, 32, 8, 4), uv(20, 36, 8, 12), uv(32, 36, 8, 12),
    ]},
    // Right arm
    BoxDef { origin: [-8.0, 12.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.0, uv: [
        uv(40, 20, 4, 12), uv(48, 20, 4, 12), uv(44, 16, 4, 4), uv(48, 16, 4, 4), uv(44, 20, 4, 12), uv(52, 20, 4, 12),
    ]},
    // Right sleeve overlay
    BoxDef { origin: [-8.0, 12.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.25, uv: [
        uv(40, 36, 4, 12), uv(48, 36, 4, 12), uv(44, 32, 4, 4), uv(48, 32, 4, 4), uv(44, 36, 4, 12), uv(52, 36, 4, 12),
    ]},
    // Left arm
    BoxDef { origin: [4.0, 12.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.0, uv: [
        uv(32, 52, 4, 12), uv(40, 52, 4, 12), uv(36, 48, 4, 4), uv(40, 48, 4, 4), uv(36, 52, 4, 12), uv(44, 52, 4, 12),
    ]},
    // Left sleeve overlay
    BoxDef { origin: [4.0, 12.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.25, uv: [
        uv(48, 52, 4, 12), uv(56, 52, 4, 12), uv(52, 48, 4, 4), uv(56, 48, 4, 4), uv(52, 52, 4, 12), uv(60, 52, 4, 12),
    ]},
    // Right leg
    BoxDef { origin: [-4.0, 0.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.0, uv: [
        uv(0, 20, 4, 12), uv(8, 20, 4, 12), uv(4, 16, 4, 4), uv(8, 16, 4, 4), uv(4, 20, 4, 12), uv(12, 20, 4, 12),
    ]},
    // Right pants overlay
    BoxDef { origin: [-4.0, 0.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.25, uv: [
        uv(0, 36, 4, 12), uv(8, 36, 4, 12), uv(4, 32, 4, 4), uv(8, 32, 4, 4), uv(4, 36, 4, 12), uv(12, 36, 4, 12),
    ]},
    // Left leg
    BoxDef { origin: [0.0, 0.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.0, uv: [
        uv(16, 52, 4, 12), uv(24, 52, 4, 12), uv(20, 48, 4, 4), uv(24, 48, 4, 4), uv(20, 52, 4, 12), uv(28, 52, 4, 12),
    ]},
    // Left pants overlay
    BoxDef { origin: [0.0, 0.0, -2.0], size: [4.0, 12.0, 4.0], inflate: 0.25, uv: [
        uv(0, 52, 4, 12), uv(8, 52, 4, 12), uv(4, 48, 4, 4), uv(8, 48, 4, 4), uv(4, 52, 4, 12), uv(12, 52, 4, 12),
    ]},
];

// ─── Renderer ───────────────────────────────────────────────────────────────

/// How far the virtual camera sits from the model, in player units.
const CAMERA_DISTANCE: f32 = 90.0;
/// Portrait output size (pixels). The model is 32 units tall.
pub(super) const RENDER_W: u32 = 150;
pub(super) const RENDER_H: u32 = 300;

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        Self {
            x: self.x / len,
            y: self.y / len,
            z: self.z / len,
        }
    }
}

/// Light comes from upper-front-left of the camera.
const LIGHT: Vec3 = Vec3 {
    x: -0.36,
    y: 0.78,
    z: 0.51,
};

/// One face: its four projected corners, texture coordinates, depth and shade.
struct ScreenFace {
    pts: [(f32, f32, f32); 4],
    uvs: [(f32, f32); 4],
    depth: f32,
    shade: f32,
}

/// Render the player model with `skin` applied at the given view angles.
///
/// * `yaw_deg` — turntable rotation around the model's Y axis.
/// * `pitch_deg` — vertical tilt (positive looks down at the player).
/// * `zoom` — 1.0 fits the full model with margin.
pub(super) fn render_player(
    skin: &SkinTexture,
    yaw_deg: f32,
    pitch_deg: f32,
    zoom: f32,
) -> Arc<RenderImage> {
    render_player_sized(skin, yaw_deg, pitch_deg, zoom, RENDER_W, RENDER_H)
}

/// Same renderer at an arbitrary output size — used for the small 3D
/// avatars on the default-skins cards (the big preview keeps RENDER_W x
/// RENDER_H).
pub(super) fn render_player_sized(
    skin: &SkinTexture,
    yaw_deg: f32,
    pitch_deg: f32,
    zoom: f32,
    out_w: u32,
    out_h: u32,
) -> Arc<RenderImage> {
    let yaw = yaw_deg.to_radians();
    let pitch = pitch_deg.to_radians();
    let (syaw, cyaw) = yaw.sin_cos();
    let (spitch, cpitch) = pitch.sin_cos();

    // Camera-space transform of a world point (model centred on 0,16,0).
    let to_camera = |p: [f32; 3]| -> [f32; 3] {
        let (x, y, z) = (p[0], p[1] - 16.0, p[2]);
        let x1 = x * cyaw + z * syaw;
        let z1 = -x * syaw + z * cyaw;
        let y2 = y * cpitch - z1 * spitch;
        let z2 = y * spitch + z1 * cpitch;
        [x1, y2, z2]
    };
    // The same rotation applied to a direction vector.
    let rotate_dir = |d: [f32; 3]| -> [f32; 3] {
        let (x, y, z) = (d[0], d[1], d[2]);
        let x1 = x * cyaw + z * syaw;
        let z1 = -x * syaw + z * cyaw;
        let y2 = y * cpitch - z1 * spitch;
        let z2 = y * spitch + z1 * cpitch;
        [x1, y2, z2]
    };

    let unit_px = zoom * (out_h as f32) / 40.0;
    let focal = unit_px * CAMERA_DISTANCE;
    let cx = out_w as f32 * 0.5;
    let cy = out_h as f32 * 0.5;
    let project = |p: [f32; 3]| -> (f32, f32, f32) {
        let denom = (p[2] + CAMERA_DISTANCE).max(1.0);
        (cx + focal * p[0] / denom, cy - focal * p[1] / denom, p[2])
    };

    // Box corners for one face as (corner index, u fraction, v fraction),
    // wound so the texture rect maps correctly onto each face.
    // Corner indexing: 0 (x0,y0,z0) 1 (x1,y0,z0) 2 (x1,y1,z0) 3 (x0,y1,z0)
    //                  4 (x0,y0,z1) 5 (x1,y0,z1) 6 (x1,y1,z1) 7 (x0,y1,z1)
    const FACES: [[(usize, f32, f32); 4]; 6] = [
        // right (x-): u runs from the back edge to the front edge
        [(0, 0.0, 0.0), (4, 1.0, 0.0), (7, 1.0, 1.0), (3, 0.0, 1.0)],
        // left (x+): u runs from the front edge to the back edge
        [(5, 0.0, 0.0), (1, 1.0, 0.0), (2, 1.0, 1.0), (6, 0.0, 1.0)],
        // top (y+): u along +x, v along +z
        [(3, 0.0, 0.0), (2, 1.0, 0.0), (6, 1.0, 1.0), (7, 0.0, 1.0)],
        // bottom (y-): u along +x, v along -z
        [(4, 0.0, 0.0), (5, 1.0, 0.0), (1, 1.0, 1.0), (0, 0.0, 1.0)],
        // front (z+): u along +x, v down
        [(4, 0.0, 0.0), (5, 1.0, 0.0), (6, 1.0, 1.0), (7, 0.0, 1.0)],
        // back (z-): u along -x, v down
        [(1, 0.0, 0.0), (0, 1.0, 0.0), (3, 1.0, 1.0), (2, 0.0, 1.0)],
    ];
    // World-space outward normals matching the face order above.
    const NORMALS: [[f32; 3]; 6] = [
        [-1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ];

    let mut faces: Vec<ScreenFace> = Vec::with_capacity(PLAYER_BOXES.len() * 6);

    for b in PLAYER_BOXES.iter() {
        let inf = b.inflate;
        let (x0, y0, z0) = (b.origin[0] - inf, b.origin[1] - inf, b.origin[2] - inf);
        let (x1, y1, z1) = (
            b.origin[0] + b.size[0] + inf,
            b.origin[1] + b.size[1] + inf,
            b.origin[2] + b.size[2] + inf,
        );
        let c = [
            to_camera([x0, y0, z0]),
            to_camera([x1, y0, z0]),
            to_camera([x1, y1, z0]),
            to_camera([x0, y1, z0]),
            to_camera([x0, y0, z1]),
            to_camera([x1, y0, z1]),
            to_camera([x1, y1, z1]),
            to_camera([x0, y1, z1]),
        ];
        let center = to_camera([
            b.origin[0] + b.size[0] / 2.0,
            b.origin[1] + b.size[1] / 2.0,
            b.origin[2] + b.size[2] / 2.0,
        ]);

        for (fi, face) in FACES.iter().enumerate() {
            let fuv = &b.uv[fi];
            let n = Vec3 {
                x: rotate_dir(NORMALS[fi])[0],
                y: rotate_dir(NORMALS[fi])[1],
                z: rotate_dir(NORMALS[fi])[2],
            }
            .normalized();
            // View direction: from the camera toward the face center.
            let view = Vec3 {
                x: center[0],
                y: center[1],
                z: center[2] + CAMERA_DISTANCE,
            }
            .normalized();
            if n.dot(view) <= 0.0 {
                continue; // backface
            }
            let shade = 0.45 + 0.55 * n.dot(LIGHT).max(0.0);

            let mut pts = [(0.0f32, 0.0f32, 0.0f32); 4];
            let mut depth = 0.0f32;
            let mut uvs = [(0.0f32, 0.0f32); 4];
            for i in 0..4 {
                let (ci, uf, vf) = face[i];
                let sp = project(c[ci]);
                pts[i] = sp;
                depth += sp.2;
                uvs[i] = (
                    fuv.x as f32 + uf * fuv.w as f32,
                    fuv.y as f32 + vf * fuv.h as f32,
                );
            }
            faces.push(ScreenFace {
                pts,
                uvs,
                depth: depth / 4.0,
                shade,
            });
        }
    }

    // Painter's algorithm: far faces first.
    faces.sort_by(|a, b| {
        b.depth
            .partial_cmp(&a.depth)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut buffer: Vec<[u8; 4]> = vec![[0, 0, 0, 0]; (out_w * out_h) as usize];
    for f in &faces {
        // Two triangles: (0,1,2) and (0,2,3).
        let buf_size = (out_w, out_h);
        raster_triangle(&mut buffer, buf_size, f, 0, 1, 2, skin);
        raster_triangle(&mut buffer, buf_size, f, 0, 2, 3, skin);
    }

    let img = image::ImageBuffer::from_fn(out_w, out_h, |x, y| {
        image::Rgba(buffer[(y * out_w + x) as usize])
    });
    Arc::new(RenderImage::new(vec![image::Frame::new(img)]))
}

/// Fill one textured triangle of a face (barycentric interpolation).
fn raster_triangle(
    buffer: &mut [[u8; 4]],
    buf_size: (u32, u32),
    f: &ScreenFace,
    a: usize,
    b: usize,
    c: usize,
    skin: &SkinTexture,
) {
    let (buf_w, buf_h) = buf_size;
    let (ax, ay) = (f.pts[a].0, f.pts[a].1);
    let (bx, by) = (f.pts[b].0, f.pts[b].1);
    let (cx, cy) = (f.pts[c].0, f.pts[c].1);
    let min_x = ax.min(bx).min(cx).floor().max(0.0) as i32;
    let max_x = ax.max(bx).max(cx).ceil().min(buf_w as f32 - 1.0) as i32;
    let min_y = ay.min(by).min(cy).floor().max(0.0) as i32;
    let max_y = ay.max(by).max(cy).ceil().min(buf_h as f32 - 1.0) as i32;
    let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if area.abs() < 1e-6 {
        return;
    }
    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
            let w0 = ((bx - x) * (cy - y) - (by - y) * (cx - x)) / area;
            let w1 = ((cx - x) * (ay - y) - (cy - y) * (ax - x)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                continue;
            }
            let u = w0 * f.uvs[a].0 + w1 * f.uvs[b].0 + w2 * f.uvs[c].0;
            let v = w0 * f.uvs[a].1 + w1 * f.uvs[b].1 + w2 * f.uvs[c].1;
            let texel = skin.sample(u, v);
            if texel[3] < 8 {
                continue;
            }
            let shade = f.shade;
            let out = [
                (texel[0] as f32 * shade) as u8,
                (texel[1] as f32 * shade) as u8,
                (texel[2] as f32 * shade) as u8,
                texel[3],
            ];
            buffer[(py as u32 * buf_w + px as u32) as usize] = out;
        }
    }
}

#[cfg(test)]
mod tests {
    // NOTE: no `use super::*` here — it would import gpui-kit's custom
    // `test` attribute macro, which then shadows the built-in #[test].
    use super::{SkinTexture, RENDER_H, RENDER_W, render_player};
    use crate::lib::javaclient::skins::SKIN_PRESETS;

    #[test]
    fn renders_a_visible_shaded_player() {
        let preset = SKIN_PRESETS[0];
        let tex = SkinTexture::from_preset(&preset);
        let frame = render_player(&tex, 18.0, 6.0, 1.0);
        let size = frame.size(0);
        assert_eq!((size.width.0 as u32, size.height.0 as u32), (RENDER_W, RENDER_H));
        let bytes = frame.as_bytes(0).expect("frame data");
        let opaque = bytes.chunks(4).filter(|c| c[3] > 200).count();
        let total = (RENDER_W * RENDER_H) as usize;
        // The player should cover a meaningful share of the portrait canvas
        // (the model is ~1/4 of the width and ~2/3 of the height).
        let ratio = opaque as f32 / total as f32;
        assert!(ratio > 0.25 && ratio < 0.9, "unexpected coverage {ratio}");
        // Face shading: not every opaque pixel is the base color (shadows).
        let colors: std::collections::HashSet<u8> = bytes
            .chunks(4)
            .filter(|c| c[3] > 200)
            .map(|c| c[0])
            .collect();
        assert!(colors.len() > 4, "expected shaded variants, got {colors:?}");
    }

    #[test]
    fn legacy_32h_skins_upgrade_to_64() {
        let mut t = SkinTexture::blank_64();
        // Paint the right-leg front face rect, then mirror it.
        for y in 0..12u32 {
            for x in 0..4u32 {
                t.put(4 + x, 20 + y, [200, 10, 10, 255]);
            }
        }
        let right = [(4u32, 16u32, 4u32, 4u32), (8, 16, 4, 4), (0, 20, 4, 12), (4, 20, 4, 12), (8, 20, 4, 12), (12, 20, 4, 12)];
        let left = [(20u32, 48u32, 4u32, 4u32), (24, 48, 4, 4), (24, 52, 4, 12), (20, 52, 4, 12), (16, 52, 4, 12), (28, 52, 4, 12)];
        t.mirror_limb(right, left);
        // Left-leg front face now holds the mirrored color.
        assert_eq!(
            t.pixels[(52 * 64 + 20) as usize],
            [200, 10, 10, 255]
        );
    }
}
