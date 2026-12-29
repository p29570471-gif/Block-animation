use horizon_mod_sdk::{Mod, Registration, game, input, render};

/// duracao da animacao em segundos
const TEMPO: f32 = 0.4;

type Pos = (i32, i32, i32);

struct Frame {
    /// lugar onde o bloco da mao iria, e se ele ja estava la
    watch: Option<(Pos, bool)>,
    /// bloco recem-colocado e o tempo da animacao
    anim: Option<(Pos, f32)>,
}

/// O espaco encostado na face que a mira esta olhando.
fn target() -> Option<Pos> {
    let h = game::raycast(4.5)?;
    let side = |point: f64, block: i32| {
        if (point - block as f64).abs() < 0.001 {
            -1
        } else if (point - block as f64 - 1.0).abs() < 0.001 {
            1
        } else {
            0
        }
    };
    let (dx, dy, dz) = (side(h.x, h.block_x), side(h.y, h.block_y), side(h.z, h.block_z));
    Some((h.block_x + dx, h.block_y + dy, h.block_z + dz))
}

fn is_item((x, y, z): Pos, item: &str) -> bool {
    game::block(x, y, z).is_some_and(|b| b.split('[').next() == Some(item))
}

impl Mod for Frame {
    fn init() -> Result<(Self, Registration), String> {
        Ok((Frame { watch: None, anim: None }, Registration::new().on_tick().on_frame()))
    }

    fn tick(&mut self, _tick: u64) {
        let Some(item) = input::held().map(|h| h.id) else {
            self.watch = None;
            return;
        };
        if let Some((pos, was_there)) = self.watch {
            if !was_there && is_item(pos, &item) {
                self.anim = Some((pos, 0.0));
            }
        }
        self.watch = target().map(|pos| (pos, is_item(pos, &item)));
    }

    fn frame(&mut self, seconds: f32) {
        let Some(((x, y, z), time)) = self.anim.as_mut() else { return };
        *time += seconds;
        let k = (*time / TEMPO).min(1.0);
        if k >= 1.0 {
            render::set_world_shapes(&[], &[]);
            self.anim = None;
            return;
        }
        // quanto falta para encaixar, desacelerando no fim
        let rest = ((1.0 - k) * (1.0 - k) * (1.0 - k)) as f64;
        let grow = 0.25 * rest + 0.003;
        let lift = 0.45 * rest;
        let (x, y, z) = (*x as f64, *y as f64, *z as f64);
        let alpha = ((1.0 - k * k) * 255.0) as u32;
        let cube = render::WorldShape::Cuboid(render::WorldBox {
            min: render::WorldPos { x: x - grow, y: y - grow + lift, z: z - grow },
            max: render::WorldPos { x: x + 1.0 + grow, y: y + 1.0 + grow + lift, z: z + 1.0 + grow },
            color: (alpha << 24) | 0xFFFFFF,
            width: 3.0,
        });
        render::set_world_shapes(&[cube], &[]);
    }
}

horizon_mod_sdk::export_mod!(Frame);
