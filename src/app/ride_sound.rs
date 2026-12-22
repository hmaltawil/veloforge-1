//! What the ride sounds like now: tells the sound thread (`sound.rs`) how
//! fast you go, how you pedal and what lies beside the road.

use super::*;
use crate::scenery::Water;
use crate::sound::{Heard, Moment, Shore, GATE_LEAD};

/// How long Settings' Listen plays, and for how much of it you pedal (s).
const LISTEN: f32 = 14.0;
const LISTEN_PEDAL: f32 = 9.0;

/// What there is to hear along the selected route.
struct Place {
    route_id: String,
    /// The water beside the road: what kind, its level and its side.
    water: Option<(Shore, f64, f32)>,
    /// Otherworld's rings over the road, by how far along they are.
    gates: Vec<f64>,
}

impl Place {
    fn of(route: &Route) -> Place {
        let spec = route.scenery.spec();
        let looped = route.is_loop();
        let level = spec.water.level(route.min_max_ele().0, looped);
        let side = spec.water.side(crate::gfx::inside_of(route), looped) as f32;
        let shore = if spec.water == Water::Sea {
            Shore::Sea
        } else {
            Shore::Lake
        };
        Place {
            route_id: route.id.clone(),
            water: level.map(|l| (shore, l, side)),
            gates: if spec.otherworld {
                crate::gfx::gates(route)
            } else {
                Vec::new()
            },
        }
    }

    /// Whether going from `from` to `to` (m) passes a ring over the road.
    fn passes_gate(&self, route: &Route, from: f64, to: f64) -> bool {
        self.gates.iter().any(|&g| {
            // On a loop, that of the lap `to` is on.
            let lap = if route.is_loop() {
                ((to - g) / route.length).floor()
            } else {
                0.0
            };
            let at = g + lap * route.length;
            from < at && at <= to
        })
    }
}

#[derive(Default)]
pub(super) struct RideSound {
    place: Option<Place>,
    /// The spot heard last (m along the ride's route), while riding.
    pos: Option<f64>,
    /// How far ahead rings over the road have been looked for.
    ahead: f64,
    rings: u32,
    listening: Option<Instant>,
}

impl RideSound {
    pub(super) fn listen(&mut self, on: bool) {
        self.listening = on.then(Instant::now);
    }
    pub(super) fn listening(&self) -> bool {
        self.listening
            .is_some_and(|t| t.elapsed().as_secs_f32() < LISTEN)
    }
}

/// How much louder a volume of `v` makes it: finer steps where it is quiet,
/// as the ear hears it.
fn gain(v: f32) -> f32 {
    v.clamp(0.0, 1.0).powf(1.5)
}

/// How much of the water is heard `up` metres above it.
fn nearness(up: f64) -> f32 {
    (1.0 / (1.0 + (up.max(0.0) / 22.0).powi(2))) as f32
}

impl App {
    pub(super) fn mute_ride(&mut self) {
        let s = &mut self.store.settings;
        s.ride_sounds = !s.ride_sounds;
        let on = s.ride_sounds;
        self.mark_dirty();
        self.notify(if on {
            "Ride sounds on"
        } else {
            "Ride sounds off"
        });
    }

    /// Tell the sound thread about this moment of the ride.
    pub(super) fn hear_ride(&mut self, ctx: &egui::Context) {
        for line in self.sound.take_log() {
            self.log_line(line);
        }
        let heard = self.heard();
        if heard.is_some() {
            // Told on, even where nothing on the screen moves.
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        self.sound.hear(heard);
    }

    fn heard(&mut self) -> Option<Heard> {
        let s = &self.store.settings;
        let r = &mut self.ride_sound;
        let sent = self.gpu.rings_sent;
        let rings = sent.wrapping_sub(std::mem::replace(&mut r.rings, sent));
        // A benchmark measures the picture alone.
        if !s.ride_sounds || self.bench.is_some() {
            r.pos = None;
            return None;
        }
        let route = &self.routes[self.route_idx];
        if r.place.as_ref().is_none_or(|p| p.route_id != route.id) {
            r.place = Some(Place::of(route));
            r.pos = None;
        }
        let place = r.place.as_ref()?;
        let pos = self.ride.route_pos();
        let ele = route.at(pos).ele;
        let spec = route.scenery.spec();
        let mut heard = Heard {
            bike: gain(s.bike_volume),
            chain: gain(s.chain_volume),
            wind: gain(s.wind_volume),
            land: gain(s.land_volume),
            chain_sound: s.chain_sound,
            tyre_sound: s.tyre_sound,
            riding: self.ride.state == ride::State::Running,
            speed: self.ride.speed as f32,
            cadence: 0.0,
            effort: self.ride.effort,
            draft: self.ride.draft as f32,
            sounds: &spec.sounds,
            hour: s.time_of_day as usize,
            rain: s.weather == Weather::Rain,
            water: place
                .water
                .map(|(shore, level, side)| (shore, nearness(ele - level), side)),
        };
        if heard.riding {
            r.listening = None;
            if self.ride.pedalling {
                heard.cadence = fresh(&self.metrics.cadence).unwrap_or(85.0);
            }
            let ahead = pos + self.ride.speed * GATE_LEAD as f64;
            // (Not after a jump: a new ride, or another way round.)
            if let Some(was) = r.pos.filter(|was| (0.0..100.0).contains(&(pos - was))) {
                let laps = |d: f64| (d / route.length).floor();
                if route.is_loop() && laps(pos) > laps(was) {
                    self.sound.moment(Moment::Lap);
                }
                if ahead > r.ahead {
                    if place.passes_gate(route, r.ahead, ahead) {
                        self.sound.moment(Moment::Gate);
                    }
                    r.ahead = ahead;
                }
                // Only Otherworld shows its rings of light, though they are
                // counted everywhere.
                if rings > 0 && spec.sounds.hum {
                    self.sound.moment(Moment::Ring(self.ride.effort));
                }
            } else {
                r.ahead = ahead;
            }
            r.pos = Some(pos);
            return Some(heard);
        }
        r.pos = None;
        if let Some(t) = r.listening.map(|t| t.elapsed().as_secs_f32()) {
            if t < LISTEN && self.tab == Tab::Settings {
                heard.riding = true;
                heard.speed = 9.0 * (t / 2.5).min(1.0);
                heard.cadence = if t < LISTEN_PEDAL { 88.0 } else { 0.0 };
                heard.effort = 0.8;
                heard.draft = 0.0;
                return Some(heard);
            }
            r.listening = None;
        }
        // Before the start and while paused the land is heard, until nobody
        // has touched anything for a while.
        (self.tab == Tab::Ride && self.stirred.elapsed() < REST_AFTER).then_some(heard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_ring_over_the_road_is_heard_once_a_lap() {
        let route = route::builtin()
            .into_iter()
            .find(|r| r.scenery.spec().otherworld)
            .unwrap();
        let place = Place::of(&route);
        assert!(place.gates.len() > 3 && place.water.is_some());
        let laps = 2;
        let mut heard = 0;
        let (mut d, step) = (0.0, 0.7);
        while d < route.length * laps as f64 {
            heard += usize::from(place.passes_gate(&route, d, d + step));
            d += step;
        }
        assert!(route.is_loop());
        assert_eq!(heard, laps * place.gates.len());
    }

    #[test]
    fn the_sea_is_loud_on_the_shore_and_faint_on_the_cliffs() {
        assert!(nearness(4.0) > 0.9);
        assert!(nearness(80.0) < 0.1);
        for r in route::builtin() {
            let p = Place::of(&r);
            assert_eq!(p.water.is_some(), r.scenery.has_water() && r.is_loop());
        }
    }
}
