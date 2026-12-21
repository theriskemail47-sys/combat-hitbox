use mod_api::{ClientHost, Hooks, RenderLevelStageEvent, WorldDepth, WorldQuad};

#[derive(Default)]
struct CombatHitbox;

#[mod_api::horizon_mod]
impl Hooks for CombatHitbox {
    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(level) = player.level(host) else {
            return;
        };
        let player_entity = player.entity();

        let Some(eye) = player_entity.eye_position(host) else {
            return;
        };
        let [yaw, pitch] = player_entity.rotation(host).unwrap_or([0.0, 0.0]);
        let yaw = f64::from(yaw).to_radians();
        let pitch = f64::from(pitch).to_radians();
        let look = [
            -yaw.sin() * pitch.cos(),
            -pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        let reach = 3.0_f64;

        let mut quads = Vec::new();
        let Some(targets) = level.online_players(host) else {
            return;
        };
        for target in targets {
            if target.uuid() == player.uuid() {
                continue;
            }
            let Some(bb) = target.entity().bounding_box(host) else {
                continue;
            };
            let in_reach = ray_hits_box(eye, look, bb, reach);
            let color = if in_reach { 0x55FF0000 } else { 0x22FFFFFF };
            push_box_quads(&mut quads, bb, color);
        }
        if !quads.is_empty() {
            let _ = event.draw.quads(&quads);
        }
    }
}

fn push_box_quads(out: &mut Vec<WorldQuad>, bb: [[f64; 3]; 2], color: u32) {
    let [min, max] = bb;
    let [x0, y0, z0] = [min[0], min[1], min[2]];
    let [x1, y1, z1] = [max[0], max[1], max[2]];
    let faces = [
        [[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]],
        [[x1, y0, z1], [x0, y0, z1], [x0, y1, z1], [x1, y1, z1]],
        [[x0, y0, z1], [x0, y0, z0], [x0, y1, z0], [x0, y1, z1]],
        [[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]],
    ];
    for corners in faces {
        out.push(WorldQuad::new(corners, color, WorldDepth::ThroughWalls));
    }
}

fn ray_hits_box(origin: [f64; 3], dir: [f64; 3], bb: [[f64; 3]; 2], max_dist: f64) -> bool {
    let mut tmin = 0.0_f64;
    let mut tmax = max_dist;
    for i in 0..3 {
        if dir[i].abs() < 1e-9 {
            if origin[i] < bb[0][i] || origin[i] > bb[1][i] {
                return false;
            }
        } else {
            let inv = 1.0 / dir[i];
            let mut t1 = (bb[0][i] - origin[i]) * inv;
            let mut t2 = (bb[1][i] - origin[i]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
    }
    true
}
