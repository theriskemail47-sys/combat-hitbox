use mod_api::{ClientHost, Hooks, RenderLevelStageEvent};

#[derive(Default)]
struct CombatHitbox;

#[mod_api::horizon_mod]
impl Hooks for CombatHitbox {
    fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        let Some(player) = host.player() else { return };
        let Some(level) = host.level() else { return };

        let eye = player.eye_position(host);
        let look = player.view_vector(host);
        let reach = 3.0_f64;

        for target in level.players(host) {
            if target.uuid(host) == player.uuid(host) {
                continue;
            }
            let Some(bb) = target.bounding_box(host) else { continue };
            let in_reach = ray_hits_box(eye, look, bb, reach);
            let color = if in_reach { 0xFFFF0000 } else { 0xFFFFFFFF };
            event.draw.draw_box(bb, color);
        }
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
