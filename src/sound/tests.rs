use super::*;
use calls::Rng;

fn ride(scenery: crate::route::Scenery) -> Heard {
    Heard {
        bike: 1.0,
        chain: 1.0,
        wind: 1.0,
        land: 1.0,
        chain_sound: ChainSound::default(),
        tyre_sound: TyreSound::default(),
        riding: true,
        speed: 9.0,
        cadence: 90.0,
        effort: 0.8,
        draft: 0.0,
        sounds: &scenery.spec().sounds,
        hour: 0,
        rain: false,
        water: Some((Shore::Sea, 1.0, -1.0)),
    }
}

const SCENERIES: [crate::route::Scenery; 6] = {
    use crate::route::Scenery::*;
    [Hills, Lake, Alpine, Coast, Japan, Otherworld]
};

/// Write every sound as a `.wav` file, to listen to (`VELOFORGE_SOUNDS` is
/// the folder). At the usual volume, as the app plays them.
#[test]
#[ignore = "writes files to listen to; run by hand"]
fn write_sounds() {
    let dir = std::path::PathBuf::from(
        std::env::var_os("VELOFORGE_SOUNDS").expect("VELOFORGE_SOUNDS=<dir>"),
    );
    std::fs::create_dir_all(&dir).unwrap();
    let usual = 0.6f32.powf(1.5);
    let write = |name: &str, s: &[[f32; 2]]| {
        let bytes = (s.len() * 4) as u32;
        let mut b = Vec::new();
        b.extend(b"RIFF");
        b.extend((36 + bytes).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(2u16.to_le_bytes());
        b.extend(48_000u32.to_le_bytes());
        b.extend(192_000u32.to_le_bytes());
        b.extend(4u16.to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend(bytes.to_le_bytes());
        for v in s.as_flattened() {
            b.extend(((v * i16::MAX as f32) as i16).to_le_bytes());
        }
        std::fs::write(dir.join(format!("{name}.wav")), b).unwrap();
    };
    // `heard` at each moment, with what happens then.
    let play = |name: &str, secs: f32, heard: &dyn Fn(f32) -> Heard, then: &[(f32, Moment)]| {
        let mut m = Mixer::new(11);
        m.patient = true;
        let mut out = Vec::new();
        let mut b = [[0.0; 2]; BLOCK];
        for i in 0..(secs * 100.0) as usize {
            let t = i as f32 / 100.0;
            for (at, what) in then {
                if (at * 100.0) as usize == i {
                    m.moment(what.clone());
                }
            }
            // The last second and a half fades, as when the ride pauses.
            let h = heard(t);
            m.block((t < secs - 1.5).then_some(&h), &mut b);
            out.extend_from_slice(&b);
        }
        write(name, &out);
    };
    for scenery in SCENERIES {
        for (hour, when) in ["day", "sunset", "night"].into_iter().enumerate() {
            let h = Heard {
                bike: usual,
                chain: usual,
                wind: usual,
                land: usual,
                speed: 8.0,
                hour,
                water: match scenery.spec().water {
                    crate::scenery::Water::None => None,
                    crate::scenery::Water::Sea => Some((Shore::Sea, 0.85, -1.0)),
                    crate::scenery::Water::Lake => Some((Shore::Lake, 0.85, 1.0)),
                },
                ..ride(scenery)
            };
            // A ring of light every third turn of the pedals.
            let mut then: Vec<(f32, Moment)> = Vec::new();
            if h.sounds.hum {
                then.extend((1..15).map(|k| (k as f32 * 2.0, Moment::Ring(0.75))));
                then.push((13.0, Moment::Gate));
            }
            let name = format!("{scenery:?}-{when}").to_lowercase();
            play(&name, 30.0, &|_| h, &then);
        }
    }
    let quiet = Heard {
        bike: usual,
        chain: usual,
        wind: usual,
        land: 0.0,
        ..ride(crate::route::Scenery::Hills)
    };
    // Up to speed, along, over the top and down without pedalling.
    let whole = |t: f32| Heard {
        speed: match t {
            t if t < 7.0 => 9.0 * (t / 7.0).sqrt(),
            t if t < 16.0 => 9.0,
            t => (9.0 + (t - 16.0) * 0.8).min(14.0),
        },
        cadence: if t < 16.0 {
            70.0 + 20.0 * (t / 7.0).min(1.0)
        } else {
            0.0
        },
        effort: if t < 7.0 { 1.2 } else { 0.75 },
        ..quiet
    };
    play(
        "bike",
        25.0,
        &whole,
        &[(9.0, Moment::Shift), (12.0, Moment::Shift)],
    );
    let behind = |t: f32| Heard {
        speed: 12.0,
        draft: if (5.0..10.0).contains(&t) { 0.33 } else { 0.0 },
        ..quiet
    };
    play("drafting", 15.0, &behind, &[]);
    let wet = Heard {
        land: usual,
        rain: true,
        speed: 7.0,
        ..quiet
    };
    play("rain", 15.0, &|_| wet, &[]);
    let beep = |cue: Cue| Moment::Beep(render(cue.notes(), 0.6));
    let lap = [
        (1.0, Moment::Lap),
        (6.0, beep(Cue::Tick)),
        (7.0, beep(Cue::Tick)),
        (8.0, beep(Cue::Tick)),
        (9.0, beep(Cue::Change)),
    ];
    let along = Heard {
        land: usual,
        ..quiet
    };
    play("lap-and-beeps", 13.0, &|_| along, &lap);
}

/// `secs` of `heard`, from a fresh mixer.
fn listen(secs: f32, heard: &Heard) -> Vec<[f32; 2]> {
    let mut m = Mixer::new(7);
    m.patient = true;
    let mut out = Vec::new();
    let mut b = [[0.0; 2]; BLOCK];
    for _ in 0..(secs * 100.0) as usize {
        m.block(Some(heard), &mut b);
        out.extend_from_slice(&b);
    }
    out
}

fn loudness(s: &[[f32; 2]]) -> f32 {
    let sum: f32 = s.as_flattened().iter().map(|v| v * v).sum();
    (sum / (2 * s.len()) as f32).sqrt()
}

#[test]
fn beeps_fade_in_and_out() {
    let samples = render(Cue::Tick.notes(), 0.5);
    assert_eq!(samples.len(), (calls::RATE * 0.11) as usize);
    assert_eq!(samples[0], 0.0);
    let peak = samples.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!((0.35..0.45).contains(&peak), "{peak}");
}

#[test]
fn every_call_can_be_played() {
    for who in Caller::ALL {
        for seed in 1..6 {
            let s = calls::call(who, &mut Rng::new(seed));
            let secs = s.len() as f32 / calls::RATE;
            assert!((0.3..25.0).contains(&secs), "{who:?} lasts {secs} s");
            let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!((peak - 1.0).abs() < 0.01, "{who:?} peaks at {peak}");
            // Neither end is cut off: that would click.
            assert!(s[0].abs() < 0.05, "{who:?} starts with a click");
            assert!(s[s.len() - 1].abs() < 0.05, "{who:?} ends with a click");
        }
    }
}

#[test]
fn every_scenery_sounds_and_none_is_too_loud() {
    for scenery in SCENERIES {
        for hour in 0..3 {
            for rain in [false, true] {
                let h = Heard {
                    hour,
                    rain,
                    ..ride(scenery)
                };
                let s = listen(6.0, &h);
                let peak = s.as_flattened().iter().fold(0.0f32, |m, v| m.max(v.abs()));
                assert!(peak < 0.95, "{scenery:?} {hour} {rain}: peak {peak}");
                let loud = loudness(&s[s.len() / 2..]);
                assert!((0.02..0.25).contains(&loud), "{scenery:?} {hour}: {loud}");
            }
        }
    }
}

#[test]
fn the_wind_rises_with_speed_and_falls_behind_a_rider() {
    let at = |speed: f32, draft: f32| {
        let h = Heard {
            speed,
            draft,
            land: 0.0,
            cadence: 0.0,
            ..ride(SCENERIES[0])
        };
        loudness(&listen(4.0, &h)[96_000..])
    };
    assert!(at(14.0, 0.0) > 1.5 * at(9.0, 0.0));
    assert!(at(9.0, 0.0) > 1.5 * at(5.0, 0.0));
    assert!(at(12.0, 0.35) < 0.93 * at(12.0, 0.0));
}

#[test]
fn going_quiet_lets_the_sound_card_go() {
    let mut m = Mixer::new(3);
    m.patient = true;
    let h = ride(crate::route::Scenery::Otherworld);
    m.moment(Moment::Gate);
    m.moment(Moment::Ring(1.0));
    let hear = |m: &mut Mixer, h: Option<&Heard>, blocks: usize| {
        let mut b = [[0.0; 2]; BLOCK];
        let mut all = Vec::new();
        for _ in 0..blocks {
            m.block(h, &mut b);
            all.extend_from_slice(&b);
        }
        all
    };
    let mut all = hear(&mut m, Some(&h), 300);
    assert!(!m.idle());
    // The ride is over: it fades without a jump, and then nothing.
    all.extend(hear(&mut m, None, 1500));
    assert!(m.idle());
    let jump = all
        .windows(2)
        .fold(0.0f32, |j, w| j.max((w[1][0] - w[0][0]).abs()));
    assert!(jump < 0.25, "{jump}");
    // A beep on its own is heard, and ends.
    m.moment(Moment::Beep(render(Cue::Done.notes(), 0.6)));
    assert!(!m.idle());
    assert!(loudness(&hear(&mut m, None, 10)) > 0.1);
    hear(&mut m, None, 400);
    assert!(m.idle());
}

#[test]
fn an_output_keeps_time() {
    // A computer without sound (one that builds the app, say) has none.
    let mut out = match output::Output::open() {
        Ok(out) => out,
        Err(e) => return println!("no output here: {e}"),
    };
    let silence = [0i16; BLOCK * 2];
    let start = Instant::now();
    for _ in 0..100 {
        if let Err(e) = out.write(&silence) {
            return println!("{} stopped: {e}", out.name());
        }
    }
    // A second of sound, less what is waiting to be played, takes most of a
    // second (or no time where the output throws it away).
    let secs = start.elapsed().as_secs_f32();
    println!("{}: a second took {secs:.2} s", out.name());
    assert!(secs < 5.0, "{secs}");
}

#[test]
fn install_hint_follows_the_system() {
    let hint = |r: &str| install_hint_for(r);
    assert!(hint("NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian\n").contains("apt install"));
    assert!(hint("ID=linuxmint\nID_LIKE=\"ubuntu debian\"\n").contains("apt install"));
    assert!(hint("ID=fedora\nVERSION_ID=41\n").contains("dnf install alsa-lib"));
    assert!(hint("ID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"\n").contains("dnf"));
    assert!(hint("ID=manjaro\nID_LIKE=arch\n").contains("pacman"));
    assert!(hint("ID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"\n").contains("zypper"));
    assert_eq!(hint("ID=nixos\n"), GENERAL_HINT);
    assert_eq!(hint(""), GENERAL_HINT);
}

/// The bike alone: no wind, and nothing around it.
fn alone(speed: f32, cadence: f32, chain_sound: ChainSound, tyre_sound: TyreSound) -> Heard {
    Heard {
        wind: 0.0,
        land: 0.0,
        speed,
        cadence,
        chain_sound,
        tyre_sound,
        ..ride(crate::route::Scenery::Hills)
    }
}

/// None of them is lost under the others, or drowns them.
fn alike(sounds: &[Vec<[f32; 2]>]) {
    let loud: Vec<f32> = sounds.iter().map(|s| loudness(&s[48_000..])).collect();
    println!("{loud:?}");
    for (i, a) in sounds.iter().enumerate() {
        assert!((0.4..2.5).contains(&(loud[i] / loud[0])), "{i}: {loud:?}");
        assert!(sounds[..i].iter().all(|b| a != b));
    }
}

#[test]
fn every_chain_and_tyre_is_heard_and_none_is_much_louder() {
    let chains = ChainSound::ALL.map(|c| listen(5.0, &alone(0.0, 90.0, c, TyreSound::Soft)));
    alike(&chains);
    let tyres = TyreSound::ALL.map(|t| {
        let h = Heard {
            chain: 0.0,
            ..alone(9.0, 0.0, ChainSound::Standard, t)
        };
        listen(5.0, &h)
    });
    alike(&tyres);
}

#[test]
fn turned_right_up_the_recorded_bike_is_not_cut_off() {
    for chain in ChainSound::ALL {
        for tyres in TyreSound::ALL {
            for cadence in [0.0, 95.0] {
                let h = Heard {
                    chain_sound: chain,
                    tyre_sound: tyres,
                    cadence,
                    effort: 1.2,
                    speed: 14.0,
                    ..ride(crate::route::Scenery::Hills)
                };
                let s = listen(6.0, &h);
                // Past the knee of `soft` now and then, no more.
                let over = s.as_flattened().iter().filter(|v| v.abs() > 0.8).count();
                let share = over as f32 / (2 * s.len()) as f32;
                assert!(share < 0.001, "{chain:?} {tyres:?} {cadence}: {share}");
            }
        }
    }
}

#[test]
fn a_recording_comes_round_without_a_jump() {
    // Long enough for the longest to come round twice.
    for chain in [ChainSound::Ridden, ChainSound::Mountain] {
        let s = listen(20.0, &alone(0.0, 88.0, chain, TyreSound::Soft));
        for (i, part) in s[48_000..].as_chunks::<24_000>().0.iter().enumerate() {
            let share = loudness(part) / loudness(&s[48_000..]);
            assert!((0.6..1.6).contains(&share), "{chain:?}, {i}: {share}");
        }
    }
}

#[test]
fn choosing_another_chain_or_tyres_does_not_click() {
    let mut m = Mixer::new(9);
    let mut b = [[0.0; 2]; BLOCK];
    let mut last = 0.0f32;
    // The biggest step within a block, and from one block to the next.
    let (mut within, mut between) = (0.0f32, 0.0f32);
    for k in 0..900 {
        let which = k / 30;
        let h = alone(
            8.0,
            85.0,
            ChainSound::ALL[which % 5],
            TyreSound::ALL[which % 3],
        );
        m.block(Some(&h), &mut b);
        if k > 0 {
            between = between.max((b[0][0] - last).abs());
        }
        for w in b.windows(2) {
            within = within.max((w[1][0] - w[0][0]).abs());
        }
        last = b[BLOCK - 1][0];
    }
    assert!(between <= within, "{between} between, {within} within");
}
