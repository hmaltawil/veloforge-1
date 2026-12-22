//! Club kits: ready-made sets of the five colours a rider wears (jersey,
//! helmet, gloves, socks, shoes), to pick instead of choosing each one.

/// The five kit colours, in the order of `store::Settings`' fields.
pub type Colours = [[u8; 3]; 5];

/// What a rider wears besides the jersey (sRGB): gloves, or none; and the
/// colour the jersey fades into, if a club chose one.
#[derive(Debug, Clone, Copy)]
pub struct Worn {
    pub second: Option<[u8; 3]>,
    pub helmet: [u8; 3],
    pub gloves: Option<[u8; 3]>,
    pub socks: [u8; 3],
    pub shoes: [u8; 3],
}

impl Default for Worn {
    fn default() -> Worn {
        Worn {
            second: None,
            helmet: USUAL[1],
            gloves: None,
            socks: USUAL[3],
            shoes: USUAL[4],
        }
    }
}

/// The colours a bike is painted in (sRGB), each chosen on its own. The
/// fork's is on a panel of the seat tube as well; the bottle's cap is the
/// jersey's colour.
#[derive(Debug, Clone, Copy)]
pub struct Bike {
    pub frame: [u8; 3],
    pub top_tube: [u8; 3],
    pub fork: [u8; 3],
    pub bottle: [u8; 3],
}

/// The usual bike, until riders choose their own.
pub const USUAL_BIKE: Bike = Bike {
    frame: [236, 237, 240],
    top_tube: [18, 114, 210],
    fork: [255, 100, 22],
    bottle: [58, 60, 65],
};

/// The usual kit, until riders choose their own; and what it was up to
/// 1.20, so that those who never changed it get the new one.
pub const USUAL: Colours = [
    [232, 32, 78],
    [77, 80, 85],
    [38, 39, 43],
    [228, 230, 234],
    [31, 32, 35],
];
pub const USUAL_BEFORE: Colours = [
    [230, 90, 40],
    [238, 238, 240],
    [44, 44, 48],
    [233, 233, 233],
    [238, 238, 239],
];

pub struct ClubKit {
    /// Kept in the settings; never change one once released.
    pub id: &'static str,
    pub name: &'static str,
    pub colours: Colours,
    /// What the jersey fades into: a colour that goes with the helmet.
    pub second: [u8; 3],
}

const WHITE: [u8; 3] = [238, 238, 240];
const BLACK: [u8; 3] = [36, 36, 40];

pub const CLUB_KITS: [ClubKit; 11] = [
    ClubKit {
        id: "harbour-road",
        name: "Harbour Road Club",
        colours: [[32, 64, 160], WHITE, BLACK, WHITE, WHITE],
        second: [150, 196, 244],
    },
    ClubKit {
        id: "hill-goats",
        name: "Hill Goats",
        colours: [[24, 110, 64], [246, 196, 30], BLACK, [246, 196, 30], BLACK],
        second: [246, 196, 30],
    },
    ClubKit {
        id: "tuesday-chaingang",
        name: "Tuesday Chaingang",
        colours: [[246, 176, 30], BLACK, BLACK, BLACK, BLACK],
        second: [208, 72, 20],
    },
    ClubKit {
        id: "quarry-lane",
        name: "Quarry Lane Wheelers",
        colours: [[208, 36, 44], WHITE, BLACK, WHITE, WHITE],
        second: [92, 12, 30],
    },
    ClubKit {
        id: "fernhill-flyers",
        name: "Fernhill Flyers",
        colours: [[20, 160, 130], WHITE, BLACK, WHITE, WHITE],
        second: [16, 72, 112],
    },
    ClubKit {
        id: "saltmarsh",
        name: "Saltmarsh Cycling Club",
        colours: [
            [132, 52, 170],
            [206, 176, 236],
            BLACK,
            [206, 176, 236],
            WHITE,
        ],
        second: [206, 176, 236],
    },
    ClubKit {
        id: "lantern-hill",
        name: "Lantern Hill Riders",
        colours: [[228, 56, 140], BLACK, BLACK, BLACK, BLACK],
        second: [94, 34, 150],
    },
    ClubKit {
        id: "windmill-wheelers",
        name: "Windmill Wheelers",
        colours: [[96, 182, 236], BLACK, BLACK, WHITE, BLACK],
        second: [30, 62, 160],
    },
    ClubKit {
        id: "copper-kettle",
        name: "Copper Kettle CC",
        colours: [
            [132, 76, 40],
            [244, 228, 196],
            BLACK,
            [244, 228, 196],
            [132, 76, 40],
        ],
        second: [244, 228, 196],
    },
    ClubKit {
        id: "midnight-spinners",
        name: "Midnight Spinners",
        colours: [[30, 30, 36], [250, 120, 30], BLACK, [250, 120, 30], BLACK],
        second: [250, 120, 30],
    },
    ClubKit {
        id: "meadow-larks",
        name: "Meadow Larks",
        colours: [[160, 220, 40], BLACK, BLACK, BLACK, BLACK],
        second: [18, 118, 72],
    },
];

/// The club kit with this id, if there is one.
pub fn find(id: &str) -> Option<&'static ClubKit> {
    CLUB_KITS.iter().find(|k| k.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_and_names_are_unique() {
        for (i, a) in CLUB_KITS.iter().enumerate() {
            for b in &CLUB_KITS[i + 1..] {
                assert_ne!(a.id, b.id);
                assert_ne!(a.name, b.name);
                assert_ne!(a.colours, b.colours);
            }
            assert!(find(a.id).is_some());
        }
        assert!(find("").is_none());
    }
}
