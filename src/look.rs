//! Looking around: a camera that flies freely through the 3D world, away
//! from the rider, and the words for the place it is at, so that place can
//! be found again (`--look`).

use crate::route::{Route, RoutePt, Shape};

/// How fast the camera can fly (metres a second); it starts at the third.
pub const SPEEDS: [f64; 8] = [1.0, 4.0, 12.0, 25.0, 50.0, 100.0, 200.0, 400.0];
const FIRST_SPEED: usize = 2;
/// How many times faster while Shift is held.
pub const HURRY: f64 = 4.0;
/// How quickly it gets up to speed and stops (a share of the way there,
/// per second).
const EASE: f64 = 9.0;
/// How fast the arrow keys turn it (radians a second).
const TURN: f64 = 1.1;
/// Nearly straight up or down, and no further.
const MAX_TILT: f64 = 1.5;
/// How close to the ground or water the camera may come (metres).
const CLEARANCE: f64 = 0.4;
/// How far from the road, and how high over it, it may go: beyond, there
/// is only the distant land.
const MAX_AWAY: f64 = 3000.0;
const MAX_HIGH: f64 = 1500.0;

/// Where the free camera is and which way it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// East, up, north (metres).
    pub eye: [f64; 3],
    /// Radians clockwise from north.
    pub yaw: f64,
    /// Radians above level.
    pub tilt: f64,
    /// The nearest road's distance along the route: what is laid along the
    /// road is drawn around here, not around the rider.
    pub d: f64,
}

/// What the keys held ask of the camera, each from -1 to 1.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wish {
    pub ahead: f64,
    pub right: f64,
    pub up: f64,
    pub turn: f64,
    pub tilt: f64,
    pub hurry: bool,
}

/// What the keys held ask of the rider: along the road and across it, each
/// from -1 to 1, and whether the pedals turn.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Nudge {
    pub on: f64,
    pub right: f64,
    pub pedals: bool,
    pub hurry: bool,
}

/// How far a nudge moves the rider in one frame (metres), and how far it
/// turns the pedals (radians).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Moved {
    pub on: f64,
    pub right: f64,
    pub pedals: f64,
}

impl Nudge {
    pub fn moves(&self) -> bool {
        self.on != 0.0 || self.right != 0.0 || self.pedals
    }

    /// The move in a frame of `dt` seconds, the keys held for `held`
    /// seconds: a tap is a centimetre or two, and holding on goes faster
    /// and faster.
    pub fn step(&self, held: f64, dt: f64) -> Moved {
        let hurry = if self.hurry { HURRY } else { 1.0 };
        let on = (0.25 + 1.5 * (held - 0.4).max(0.0).powi(2)).min(12.0);
        let right = (0.25 + 0.5 * (held - 0.4).max(0.0)).min(1.0);
        Moved {
            on: self.on * on * hurry * dt,
            right: self.right * right * hurry * dt,
            pedals: if self.pedals { 1.5 * hurry * dt } else { 0.0 },
        }
    }
}

/// The free camera in flight.
#[derive(Debug, Clone)]
pub struct Flight {
    pub look: Look,
    speed: usize,
    /// How it moves now (metres a second: east, up, north).
    velocity: [f64; 3],
}

impl Look {
    /// From `eye`, looking at `target`.
    pub fn at(route: &Route, eye: [f64; 3], target: [f64; 3], near: f64) -> Look {
        let (dx, dy, dz) = (target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]);
        Look {
            eye,
            yaw: dx.atan2(dz),
            tilt: dy.atan2(dx.hypot(dz)).clamp(-MAX_TILT, MAX_TILT),
            d: nearest(route, eye, near),
        }
    }

    /// How far to the right of the road the camera is (left: below nought),
    /// and how far above it.
    pub fn beside_road(&self, route: &Route) -> (f64, f64) {
        let p = route.at(self.d);
        (aside(&p, self.eye), self.eye[1] - p.ele)
    }

    /// The place as `--look` takes it: east, up, north, the way it faces
    /// and how far it is tilted (degrees).
    pub fn arg(&self) -> String {
        format!(
            "{:.1},{:.1},{:.1},{:.0},{:.0}",
            self.eye[0],
            self.eye[1],
            self.eye[2],
            self.yaw.to_degrees().rem_euclid(360.0),
            self.tilt.to_degrees()
        )
    }

    /// The place `--look` names, on `route`.
    pub fn from_arg(route: &Route, arg: &str) -> Option<Look> {
        let v: Vec<f64> = arg
            .split(',')
            .map(|p| p.trim().parse::<f64>().ok().filter(|v| v.is_finite()))
            .collect::<Option<_>>()?;
        let &[x, y, z, yaw, tilt] = v.as_slice() else {
            return None;
        };
        let eye = [x, y, z];
        Some(Look {
            eye,
            yaw: yaw.to_radians(),
            tilt: tilt.to_radians().clamp(-MAX_TILT, MAX_TILT),
            d: nearest(route, eye, 0.0),
        })
    }

    /// The place in words and as arguments that open the app there.
    pub fn describe(&self, route: &Route) -> String {
        let (aside, up) = self.beside_road(route);
        let side = if aside < 0.0 { "left" } else { "right" };
        let reverse = if route.is_reversed() {
            " --reverse"
        } else {
            ""
        };
        format!(
            "{}, km {:.2}, {:.0} m {side} of the road, {up:.0} m above it\n\
             --demo --route {}{reverse} --look {}",
            route.name,
            route.along(self.d) / 1000.0,
            aside.abs(),
            route.base_id(),
            self.arg()
        )
    }
}

impl Flight {
    pub fn new(look: Look) -> Flight {
        Flight {
            look,
            speed: FIRST_SPEED,
            velocity: [0.0; 3],
        }
    }

    pub fn speed(&self) -> f64 {
        SPEEDS[self.speed]
    }

    /// Fly faster or slower from now on, by `steps`.
    pub fn change_speed(&mut self, steps: i32) {
        self.speed = self
            .speed
            .saturating_add_signed(steps as isize)
            .min(SPEEDS.len() - 1);
    }

    pub fn moving(&self) -> bool {
        self.velocity.iter().any(|v| v.abs() > 0.01)
    }

    /// Turn by `yaw` to the right and `tilt` upwards (radians).
    pub fn turn(&mut self, yaw: f64, tilt: f64) {
        let l = &mut self.look;
        l.yaw = (l.yaw + yaw).rem_euclid(std::f64::consts::TAU);
        l.tilt = (l.tilt + tilt).clamp(-MAX_TILT, MAX_TILT);
    }

    /// Move on by `dt` seconds. `ground`: how high the land or water is at
    /// a spot (east, north), where that is known.
    pub fn step(
        &mut self,
        route: &Route,
        wish: Wish,
        dt: f64,
        ground: impl Fn(f64, f64) -> Option<f64>,
    ) {
        self.turn(wish.turn * TURN * dt, wish.tilt * TURN * dt);
        let (sy, cy) = self.look.yaw.sin_cos();
        let (st, ct) = self.look.tilt.sin_cos();
        let way = [
            wish.ahead * sy * ct + wish.right * cy,
            wish.ahead * st + wish.up,
            wish.ahead * cy * ct - wish.right * sy,
        ];
        let long = way.iter().map(|v| v * v).sum::<f64>().sqrt().max(1.0);
        let speed = self.speed() * if wish.hurry { HURRY } else { 1.0 };
        let k = 1.0 - (-dt * EASE).exp();
        for (i, w) in way.into_iter().enumerate() {
            self.velocity[i] += (w / long * speed - self.velocity[i]) * k;
            self.look.eye[i] += self.velocity[i] * dt;
        }
        self.settle(route, ground);
    }

    /// Move `by` metres along the road, keeping beside it and turned to it
    /// as now.
    pub fn along(&mut self, route: &Route, by: f64, ground: impl Fn(f64, f64) -> Option<f64>) {
        let from = route.at(self.look.d);
        let (aside, up) = self.look.beside_road(route);
        let mut d = self.look.d + by;
        if route.shape() == Shape::PointToPoint {
            d = d.clamp(0.0, route.span());
        }
        let to = route.at(d);
        let l = &mut self.look;
        l.eye = [
            to.x + aside * to.heading.cos(),
            to.ele + up,
            to.z - aside * to.heading.sin(),
        ];
        l.d = d;
        self.velocity = [0.0; 3];
        self.turn(to.heading - from.heading, 0.0);
        self.settle(route, ground);
    }

    /// Straight to `look`.
    pub fn go(&mut self, look: Look) {
        self.look = look;
        self.velocity = [0.0; 3];
    }

    /// On a loop, count the road from the lap of `d` (where the rider is),
    /// once it is more than a lap away: the road's pattern is worked out
    /// from the distance, and breaks up when that grows without end.
    pub fn on_lap_of(&mut self, route: &Route, d: f64) {
        if route.shape() == Shape::Loop && (self.look.d - d).abs() > route.length {
            self.look.d -= ((self.look.d - d) / route.length).round() * route.length;
        }
    }

    /// To the middle of the road beside it, at a rider's height, looking
    /// along it.
    pub fn onto_road(&mut self, route: &Route) {
        let p = route.at(self.look.d);
        self.look.eye = [p.x, p.ele + 1.7, p.z];
        self.look.yaw = p.heading;
        self.look.tilt = 0.0;
        self.velocity = [0.0; 3];
    }

    /// Keep it over the ground and not too far from the road, and find the
    /// road nearest to it.
    fn settle(&mut self, route: &Route, ground: impl Fn(f64, f64) -> Option<f64>) {
        let l = &mut self.look;
        l.d = nearest(route, l.eye, l.d);
        let p = route.at(l.d);
        let away = (l.eye[0] - p.x).hypot(l.eye[2] - p.z);
        if away > MAX_AWAY {
            let back = MAX_AWAY / away;
            l.eye[0] = p.x + (l.eye[0] - p.x) * back;
            l.eye[2] = p.z + (l.eye[2] - p.z) * back;
        }
        let mut floor = ground(l.eye[0], l.eye[2]).unwrap_or(f64::MIN);
        if away < crate::gfx::ROAD_HALF_WIDTH {
            floor = floor.max(p.ele);
        }
        l.eye[1] = l.eye[1].min(p.ele + MAX_HIGH).max(floor + CLEARANCE);
    }
}

/// How far to the right of the road at `p` the spot `eye` is.
fn aside(p: &RoutePt, eye: [f64; 3]) -> f64 {
    (eye[0] - p.x) * p.heading.cos() - (eye[2] - p.z) * p.heading.sin()
}

/// The distance along `route` of the road nearest to `eye`, on the lap of a
/// loop that brings it closest to `near`.
fn nearest(route: &Route, eye: [f64; 3], near: f64) -> f64 {
    let pts = route.points();
    let far = |p: &RoutePt| {
        // Height too: between a hairpin climb's stretches, the one as high.
        (p.x - eye[0]).powi(2) + (p.ele - eye[1]).powi(2) + (p.z - eye[2]).powi(2)
    };
    let i = (0..pts.len())
        .min_by(|&a, &b| far(&pts[a]).total_cmp(&far(&pts[b])))
        .unwrap_or(0);
    // Between the points: where the road runs square to the way there.
    let step = crate::route::STEP;
    let mut d = i as f64 * step;
    let (lo, hi) = (d - step, d + step);
    for _ in 0..4 {
        let p = route.at(d);
        let ahead = (eye[0] - p.x) * p.heading.sin() + (eye[2] - p.z) * p.heading.cos();
        d = (d + ahead.clamp(-step, step) * 0.8).clamp(lo, hi);
    }
    if route.shape() == Shape::PointToPoint {
        return d.clamp(0.0, route.span());
    }
    let lap = route.length;
    let d = d.rem_euclid(lap);
    d + ((near - d) / lap).round() * lap
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(_: f64, _: f64) -> Option<f64> {
        None
    }

    fn beside(route: &Route, d: f64, aside: f64, up: f64) -> [f64; 3] {
        let p = route.at(d);
        [
            p.x + aside * p.heading.cos(),
            p.ele + up,
            p.z - aside * p.heading.sin(),
        ]
    }

    #[test]
    fn the_road_nearest_the_camera_is_found() {
        for r in crate::route::builtin() {
            for share in [0.1, 0.35, 0.8] {
                let d = share * r.length;
                let found = nearest(&r, beside(&r, d, 4.0, 1.0), 0.0);
                // (The road may pass the same spot twice.)
                let (a, b) = (r.at(found), r.at(d));
                let off = (a.x - b.x).hypot(a.z - b.z);
                assert!(off < 1.0, "{} at {d:.0}: {off:.1} m off", r.name);
            }
        }
    }

    #[test]
    fn the_nearest_road_stays_on_the_lap_being_looked_at() {
        let r = crate::route::builtin()
            .into_iter()
            .find(|r| r.is_loop())
            .unwrap();
        let eye = beside(&r, 40.0, 3.0, 2.0);
        assert!((nearest(&r, eye, 0.0) - 40.0).abs() < 1.0);
        let next = r.length + 40.0;
        assert!((nearest(&r, eye, r.length - 20.0) - next).abs() < 1.0);
        assert!((nearest(&r, eye, 3.0 * r.length) - 3.0 * r.length - 40.0).abs() < 1.0);
    }

    #[test]
    fn a_place_copied_is_the_place_opened() {
        for r in crate::route::builtin().iter().take(3) {
            let eye = beside(r, 1500.0, -35.0, 12.0);
            let look = Look::at(r, eye, beside(r, 1600.0, 0.0, 0.0), 1500.0);
            let words = look.describe(r);
            let arg = words.split("--look ").nth(1).unwrap();
            let back = Look::from_arg(r, arg).unwrap();
            for i in 0..3 {
                assert!((back.eye[i] - look.eye[i]).abs() < 0.06);
            }
            let turned = (back.yaw - look.yaw).rem_euclid(std::f64::consts::TAU);
            assert!(turned.min(std::f64::consts::TAU - turned) < 0.01);
            assert!((back.tilt - look.tilt).abs() < 0.01);
        }
        let r = &crate::route::builtin()[0];
        for bad in ["", "1,2,3", "1,2,3,4,x", "1,2,3,4,5,6", "1,2,NaN,4,5"] {
            assert!(Look::from_arg(r, bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn it_flies_where_it_looks_and_never_into_the_ground() {
        let r = &crate::route::builtin()[0];
        let eye = beside(r, 1000.0, 60.0, 30.0);
        let mut f = Flight::new(Look::at(r, eye, [eye[0] + 10.0, eye[1], eye[2]], 1000.0));
        let ahead = Wish {
            ahead: 1.0,
            ..Default::default()
        };
        for _ in 0..60 {
            f.step(r, ahead, 1.0 / 30.0, flat);
        }
        // Two seconds east at 12 m/s, less the time to get going.
        let gone = f.look.eye[0] - eye[0];
        assert!((20.0..24.0).contains(&gone), "{gone:.1} m");
        assert!((f.look.eye[2] - eye[2]).abs() < 0.1);
        let ground = |_: f64, _: f64| Some(eye[1] - 5.0);
        f.turn(0.0, -3.0);
        for _ in 0..200 {
            f.step(r, ahead, 1.0 / 30.0, ground);
        }
        assert!((f.look.eye[1] - (eye[1] - 5.0 + CLEARANCE)).abs() < 1e-6);
    }

    #[test]
    fn a_tap_nudges_the_rider_a_little_and_holding_moves_them_far() {
        let on = Nudge {
            on: 1.0,
            ..Default::default()
        };
        let after = |secs: f64| {
            let dt = 1.0 / 60.0;
            let frames = (secs / dt).round() as usize;
            (0..frames)
                .map(|i| on.step(i as f64 * dt, dt).on)
                .sum::<f64>()
        };
        assert!((0.01..0.04).contains(&after(0.1)), "{}", after(0.1));
        assert!((0.3..1.5).contains(&after(1.0)), "{}", after(1.0));
        assert!((20.0..60.0).contains(&after(5.0)), "{}", after(5.0));
    }

    #[test]
    fn it_stays_within_reach_of_the_road() {
        let r = &crate::route::builtin()[0];
        let mut f = Flight::new(Look::at(r, beside(r, 500.0, 5.0, 5.0), [0.0; 3], 500.0));
        f.change_speed(20);
        f.look.tilt = 0.0;
        let away = Wish {
            ahead: 1.0,
            up: 1.0,
            hurry: true,
            ..Default::default()
        };
        for _ in 0..3000 {
            f.step(r, away, 1.0 / 30.0, flat);
        }
        let (_, up) = f.look.beside_road(r);
        let p = r.at(f.look.d);
        assert!((f.look.eye[0] - p.x).hypot(f.look.eye[2] - p.z) < MAX_AWAY + 20.0);
        assert!(up < MAX_HIGH + 20.0);
    }

    #[test]
    fn moving_along_the_road_keeps_beside_it() {
        for r in crate::route::builtin() {
            let mut f = Flight::new(Look::at(
                &r,
                beside(&r, 700.0, 5.0, 3.0),
                beside(&r, 720.0, 5.0, 3.0),
                700.0,
            ));
            f.along(&r, 250.0, flat);
            let want = beside(&r, 950.0, 5.0, 3.0);
            let off = (f.look.eye[0] - want[0]).hypot(f.look.eye[2] - want[2]);
            assert!(off < 1.5, "{}: {off:.1} m off", r.name);
        }
    }
    #[test]
    fn round_and_round_a_loop_it_stays_near_the_riders_lap() {
        let r = &crate::route::builtin()[0];
        let eye = beside(r, 700.0, 5.0, 3.0);
        let mut f = Flight::new(Look::at(r, eye, [0.0; 3], 700.0));
        let rider = 5.0 * r.length + 40.0;
        for _ in 0..200 {
            f.along(r, r.length - 1.0, flat);
            f.on_lap_of(r, rider);
            assert!((f.look.d - rider).abs() <= r.length);
        }
    }
}
