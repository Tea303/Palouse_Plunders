use super::enemy::EnemyKind;
use super::environment::{Scenery, SceneryKind};
use macroquad::prelude::{Rect, Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Fields,
    Campus,
    Downtown,
}
impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fields => "Palouse Fields",
            Self::Campus => "WSU Campus",
            Self::Downtown => "Downtown Pullman",
        }
    }
    pub fn landmarks(self) -> &'static [Landmark] {
        match self {
            Self::Fields => FIELDS,
            Self::Campus => CAMPUS,
            Self::Downtown => DOWNTOWN,
        }
    }
    pub fn pavement(self) -> &'static [Rect] {
        match self {
            Self::Fields => &[],
            Self::Campus => CAMPUS_PAVEMENT,
            Self::Downtown => DOWNTOWN_PAVEMENT,
        }
    }
    pub fn is_vehicle_lane(self, index: usize) -> bool {
        match self {
            Self::Fields => false,
            Self::Campus => index < 5,
            Self::Downtown => index != 9,
        }
    }
    pub fn street_prop_clear(self, p: Vec2, margin: f32) -> bool {
        let footprint = Rect::new(p.x - margin, p.y - margin, 2. * margin, 2. * margin);
        footprint.x >= 0.
            && footprint.y >= 0.
            && footprint.x + footprint.w <= 3200.
            && footprint.y + footprint.h <= 2400.
            && self
                .pavement()
                .iter()
                .enumerate()
                .all(|(i, r)| !self.is_vehicle_lane(i) || !intersects(*r, footprint))
            && (self != Self::Campus || campus_stadium_distance(p) > 31. + margin * 1.42)
            && self
                .landmarks()
                .iter()
                .all(|l| !intersects(l.bounds, footprint))
            && (self != Self::Downtown || RIVER_BLOCKS.iter().all(|r| !intersects(*r, footprint)))
    }
    pub fn regular(self, wave: u32, n: usize) -> EnemyKind {
        use EnemyKind::*;
        let roster: &[EnemyKind] = match self {
            Self::Fields => &[
                Squirrel, Coyote, Raven, Tumbleweed, Scarecrow, WildBoar, Moose, Bear,
            ],
            Self::Campus => &[
                Squirrel,
                Husky,
                ScooterRider,
                WsuPolice,
                RivalMascot,
                FratGuy,
            ],
            Self::Downtown => &[StreetPigeon, Police, BeerCan, RunawayCart, ScooterRider],
        };
        let unlocked = (wave.max(1) as usize).min(roster.len());
        roster[n % unlocked]
    }
    pub fn boss(self, minute: u32) -> Option<EnemyKind> {
        use EnemyKind::*;
        let i = match minute {
            3 => 0,
            6 => 1,
            10 => 2,
            _ => return None,
        };
        Some(match self {
            Self::Fields => [MooseBoss, BearBoss, HarvestReaper][i],
            Self::Campus => [HuskyBoss, ScooterBoss, MascotBoss][i],
            Self::Downtown => [PoliceBoss, CartBoss, KegKing][i],
        })
    }
    pub fn layout_scale(self) -> f32 {
        if self == Self::Fields { 1. } else { 1.5 }
    }
    pub fn spawn_point(self, arena: Vec2) -> Vec2 {
        if arena.x < 3200. {
            return arena * 0.5;
        }
        let p = match self {
            Self::Campus => vec2(1415., 1012.),
            Self::Downtown => vec2(1440., 1195.),
            Self::Fields => vec2(1600., 1200.),
        };
        p * vec2(arena.x / 3200., arena.y / 2400.)
    }
    pub fn obstacles_for_size(self, arena: Vec2) -> Vec<Scenery> {
        let factor = if self == Self::Fields {
            Vec2::ONE
        } else {
            vec2(arena.x / 3200., arena.y / 2400.)
        };
        let mut result = self.obstacles();
        for o in &mut result {
            let r = o.bounds;
            o.bounds = Rect::new(
                r.x * factor.x,
                r.y * factor.y,
                r.w * factor.x,
                r.h * factor.y,
            );
        }
        result
    }
    pub fn spawn_near(self, player: Vec2, arena: Vec2, n: usize, radius: f32) -> Option<Vec2> {
        let obstacles = self.obstacles_for_size(arena);
        // PALOUSE_RANDOM_SPAWNS_V016: mix local-ring and map-wide samples.
        let margin = Vec2::splat(radius + 10.0);
        if arena.x > 2.0 * margin.x && arena.y > 2.0 * margin.y {
            for _attempt in 0..64 {
                let p = if macroquad::rand::gen_range(0, 4) != 0 {
                    let a = macroquad::rand::gen_range(0.0f32, std::f32::consts::TAU);
                    let d = macroquad::rand::gen_range(440.0f32, 1050.0f32);
                    player + vec2(a.cos(), a.sin()) * d
                } else {
                    vec2(
                        macroquad::rand::gen_range(margin.x, arena.x - margin.x),
                        macroquad::rand::gen_range(margin.y, arena.y - margin.y),
                    )
                };
                if p.x < margin.x
                    || p.y < margin.y
                    || p.x > arena.x - margin.x
                    || p.y > arena.y - margin.y
                    || p.distance(player) < 390.0
                {
                    continue;
                }
                if obstacles.iter().all(|o| {
                    let r = o.bounds;
                    !contains(
                        Rect::new(
                            r.x - radius - 6.0,
                            r.y - radius - 6.0,
                            r.w + 2.0 * radius + 12.0,
                            r.h + 2.0 * radius + 12.0,
                        ),
                        p,
                    )
                }) {
                    return Some(p);
                }
            }
        }
        for attempt in 0..24 {
            let a = (n as f32 * 2.399963 + attempt as f32 * 0.71) % std::f32::consts::TAU;
            let dist = 520.0 + (attempt % 3) as f32 * 80.0;
            let margin = Vec2::splat(radius + 10.0);
            let p = (player + vec2(a.cos(), a.sin()) * dist).clamp(margin, arena - margin);
            if p.distance(player) < 390.0 {
                continue;
            }
            if obstacles.iter().all(|o| {
                let r = o.bounds;
                !contains(
                    Rect::new(
                        r.x - radius,
                        r.y - radius,
                        r.w + radius * 2.0,
                        r.h + radius * 2.0,
                    ),
                    p,
                )
            }) {
                return Some(p);
            }
        }
        let mut best = None;
        for ix in 1..16 {
            for iy in 1..12 {
                let p = vec2(arena.x * ix as f32 / 16.0, arena.y * iy as f32 / 12.0);
                let clear = obstacles.iter().all(|o| {
                    let r = o.bounds;
                    !contains(
                        Rect::new(
                            r.x - radius,
                            r.y - radius,
                            r.w + radius * 2.0,
                            r.h + radius * 2.0,
                        ),
                        p,
                    )
                });
                if clear
                    && p.distance(player) >= 390.0
                    && best.is_none_or(|old: Vec2| p.distance(player) < old.distance(player))
                {
                    best = Some(p);
                }
            }
        }
        best
    }
    pub fn obstacles(self) -> Vec<Scenery> {
        let mut result: Vec<Scenery> = self
            .landmarks()
            .iter()
            .map(|l| Scenery {
                kind: match l.style {
                    Style::Tree => SceneryKind::Tree,
                    Style::Rock => SceneryKind::Rock,
                    _ => SceneryKind::Building,
                },
                bounds: l.bounds,
            })
            .collect();
        if self == Self::Downtown {
            // The two bridges leave walkable connections across the river.
            for r in RIVER_BLOCKS {
                result.push(Scenery {
                    kind: SceneryKind::Rock,
                    bounds: *r,
                });
            }
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Barn,
    Silo,
    Farmhouse,
    Tree,
    Rock,
    ClockTower,
    Thompson,
    Academic,
    Glass,
    Stadium,
    Shop,
    Flatiron,
    Library,
    Visitor,
    Shiki,
}
#[derive(Debug, Clone, Copy)]
pub struct Landmark {
    pub name: &'static str,
    pub style: Style,
    pub bounds: Rect,
}
const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}
const fn mark(name: &'static str, style: Style, x: f32, y: f32, w: f32, h: f32) -> Landmark {
    Landmark {
        name,
        style,
        bounds: rect(x, y, w, h),
    }
}

const FIELDS: &[Landmark] = &[
    mark("Red barn", Style::Barn, 2070.0, 850.0, 230.0, 145.0),
    mark("Grain silo", Style::Silo, 2340.0, 835.0, 65.0, 90.0),
    mark("Farmhouse", Style::Farmhouse, 2510.0, 840.0, 135.0, 110.0),
    mark("Equipment shed", Style::Barn, 450.0, 1670.0, 170.0, 105.0),
    mark("", Style::Tree, 1990.0, 790.0, 60.0, 55.0),
    mark("", Style::Tree, 2450.0, 780.0, 65.0, 60.0),
    mark("", Style::Tree, 2670.0, 900.0, 60.0, 55.0),
    mark("", Style::Tree, 600.0, 550.0, 75.0, 65.0),
    mark("", Style::Tree, 690.0, 620.0, 60.0, 60.0),
    mark("", Style::Tree, 850.0, 1830.0, 75.0, 70.0),
    mark("", Style::Tree, 910.0, 1900.0, 55.0, 55.0),
    mark("", Style::Tree, 2700.0, 1700.0, 80.0, 65.0),
    mark("", Style::Rock, 350.0, 1510.0, 52.0, 36.0),
    mark("", Style::Rock, 1980.0, 440.0, 46.0, 33.0),
    mark("", Style::Rock, 2790.0, 2040.0, 75.0, 48.0),
    mark("", Style::Rock, 1060.0, 2060.0, 45.0, 34.0),
    // PALOUSE_BUILDINGS_V016
    mark("Machine shed", Style::Barn, 275.0, 400.0, 200.0, 130.0),
    mark("Grain storage", Style::Silo, 2760.0, 710.0, 65.0, 90.0),
    mark(
        "Farm equipment barn",
        Style::Barn,
        2660.0,
        1900.0,
        205.0,
        110.0,
    ),
    mark("Farmstead", Style::Farmhouse, 1250.0, 1750.0, 170.0, 120.0),
];
const CAMPUS: &[Landmark] = &[
    mark("Honors Hall", Style::Academic, 171.4, 537.1, 131.4, 151.4),
    mark(
        "McCroskey Hall",
        Style::Academic,
        517.1,
        442.9,
        102.9,
        114.3,
    ),
    mark("Thompson Hall", Style::Thompson, 514.3, 711.4, 85.7, 160.0),
    mark("Goertzen Hall", Style::Academic, 460.0, 928.6, 120.0, 105.7),
    mark("Morrill Hall", Style::Academic, 500.0, 1108.6, 65.7, 105.7),
    mark("Murrow Hall", Style::Academic, 654., 873., 185., 189.),
    mark("Avery Hall", Style::Academic, 808.6, 545.7, 185.7, 54.3),
    mark("Bryan Hall", Style::ClockTower, 917.1, 645.7, 105.7, 197.1),
    mark(
        "Kimbrough Hall",
        Style::Academic,
        948.6,
        340.0,
        208.6,
        157.1,
    ),
    mark("Van Doren Hall", Style::Academic, 1120.0, 540.0, 94.3, 74.3),
    mark("Holland Library", Style::Library, 1200., 655., 147., 282.),
    mark("Terrell Library", Style::Library, 1410.0, 824.0, 56.0, 56.0),
    mark("CUB / The Bookie", Style::Glass, 1535., 740., 390., 218.),
    mark("Bohler Gym", Style::Academic, 1657.1, 117.1, 200.0, 168.6),
    mark(
        "Hollingbery Fieldhouse",
        Style::Academic,
        1400.0,
        28.6,
        197.1,
        300.0,
    ),
    mark("Smith Gym", Style::Academic, 1208.6, 120.0, 162.9, 165.7),
    mark(
        "Cougar Football Complex",
        Style::Academic,
        1894.3,
        351.4,
        120.0,
        340.0,
    ),
    mark(
        "Martin Stadium / Gesa Field",
        Style::Stadium,
        2028.6,
        322.9,
        557.1,
        454.3,
    ),
    mark("College Hall", Style::Academic, 1095., 1084., 215., 100.),
    mark(
        "Wilson-Short Hall",
        Style::Academic,
        1595.,
        1090.,
        174.,
        120.,
    ),
    mark(
        "Jordan Schnitzer Museum",
        Style::Glass,
        1845.,
        1090.,
        177.,
        88.,
    ),
    mark("Smith CUE", Style::Glass, 1840.0, 1228.6, 151.4, 222.9),
    mark(
        "Fine Arts Center",
        Style::Academic,
        2091.4,
        1137.1,
        254.3,
        194.3,
    ),
    mark("Todd Hall", Style::Academic, 1151.4, 1262.9, 331.4, 97.1),
    mark(
        "Johnson Tower",
        Style::Academic,
        1500.0,
        1348.6,
        217.1,
        94.3,
    ),
    mark(
        "Eastlick Hall",
        Style::Academic,
        648.6,
        1237.1,
        137.1,
        168.6,
    ),
    mark("Heald Hall", Style::Academic, 660.0, 1428.6, 194.3, 97.1),
    mark("Fulmer Hall", Style::Academic, 1114.3, 1482.9, 442.9, 108.6),
    mark(
        "Carpenter Hall",
        Style::Academic,
        145.7,
        1225.7,
        108.6,
        162.9,
    ),
    mark("Daggy Hall", Style::Academic, 265.7, 1274.3, 245.7, 271.4),
    mark(
        "Webster Hall",
        Style::Academic,
        1311.4,
        1722.9,
        417.1,
        111.4,
    ),
    mark(
        "Cleveland Hall",
        Style::Academic,
        571.4,
        1717.1,
        271.4,
        117.1,
    ),
    mark("The Spark", Style::Glass, 742.9, 1900.0, 188.6, 191.4),
    mark(
        "Stimson Hall",
        Style::Academic,
        1031.4,
        1700.0,
        214.3,
        128.6,
    ),
    mark(
        "Chinook Student Center",
        Style::Academic,
        871.4,
        140.0,
        257.1,
        180.0,
    ),
    mark(
        "French Administration",
        Style::Academic,
        2702.9,
        1002.9,
        362.9,
        208.6,
    ),
    mark("McCoy Hall", Style::Academic, 2151.4, 1762.9, 194.3, 371.4),
    mark("Bustad Hall", Style::Academic, 2397.1, 1671.4, 291.4, 202.9),
    mark("Wegner Hall", Style::Academic, 1891.4, 1905.7, 220.0, 140.0),
    mark(
        "Washington Building",
        Style::Academic,
        651.4,
        2200.0,
        140.0,
        154.3,
    ),
];
// North-up game-space reference: WSU campus map and CUB Terrell Mall aerial.
// The central mall and rooftop courtyard are pedestrian surfaces, not car lanes.
pub const CAMPUS_MALL: Rect = rect(840., 966., 1620., 94.);
pub const TERRELL_COURTYARD: Rect = rect(1347., 740., 188., 226.);
pub const CAMPUS_FIELD: Rect = rect(1408., 397., 464., 305.);
pub const CAMPUS_STADIUM_WAY: &[Vec2] = &[
    vec2(2617., 1290.),
    vec2(2490., 1304.),
    vec2(2410., 1385.),
    vec2(2245., 1500.),
    vec2(2070., 1610.),
    vec2(1880., 1745.),
    vec2(1788., 1855.),
    vec2(1600., 1935.),
    vec2(1395., 2055.),
    vec2(1300., 2129.),
];
pub fn campus_stadium_distance(p: Vec2) -> f32 {
    CAMPUS_STADIUM_WAY
        .windows(2)
        .map(|s| {
            let d = s[1] - s[0];
            let u = ((p - s[0]).dot(d) / d.length_squared()).clamp(0., 1.);
            p.distance(s[0] + d * u)
        })
        .fold(f32::INFINITY, f32::min)
}
const CAMPUS_PAVEMENT: &[Rect] = &[
    // Actual vehicle streets (first five only).
    rect(37.1, 454.3, 65.7, 1157.1),
    rect(114.3, 1596., 1760., 44.),
    rect(2588., 814.3, 66.3, 500.),
    rect(2654.3, 897.1, 545.7, 71.4),
    rect(0., 2098., 1311.4, 62.),
    // Glenn Terrell Friendship Mall and library courtyard.
    CAMPUS_MALL,
    TERRELL_COURTYARD,
    // Library Road and connections to Bryan, Murrow, Rogers Field and the CUB.
    rect(1040., 621., 100., 345.),
    rect(840., 850., 200., 116.),
    rect(940., 602., 262., 44.),
    rect(1140., 620., 60., 40.),
    rect(1347., 704., 188., 36.),
    rect(1510., 704., 416., 36.),
    rect(1925., 780., 540., 88.),
    rect(1925., 868., 120., 98.),
    rect(2460., 950., 128., 100.),
    // Routes to Todd, Wilson-Short, CUE and south campus; no grass-covered dead ends.
    rect(1320., 1060., 106., 202.),
    rect(1460., 1060., 120., 265.),
    rect(1774., 1060., 66., 400.),
    rect(2022., 1060., 69., 390.),
    rect(839., 1090., 250., 48.),
    rect(839., 1140., 66., 456.),
    rect(1080., 1184., 240., 55.),
    rect(1110., 1360., 375., 65.),
    rect(860., 1448., 250., 55.),
    rect(1718., 1350., 56., 246.),
    rect(520., 1550., 320., 46.),
    rect(955., 1640., 68., 270.),
    rect(932., 1850., 380., 52.),
    rect(1250., 1640., 62., 190.),
    rect(280., 690., 230., 54.),
    rect(605., 680., 265., 54.),
    rect(630., 320., 60., 550.),
    rect(690., 502., 120., 40.),
    rect(1158., 330., 48., 290.),
    rect(1335., 330., 72., 290.),
    rect(1600., 330., 286., 62.),
    rect(1868., 395., 26., 305.),
    rect(2014., 783., 570., 30.),
    rect(2700., 1213., 365., 45.),
];
const DOWNTOWN: &[Landmark] = &[
    mark(
        "Neill Public Library",
        Style::Library,
        691.0,
        449.8,
        238.2,
        130.8,
    ),
    mark("Pullman Depot", Style::Academic, 852.0, 288.8, 261.6, 93.9),
    mark(
        "Gladish Community Center",
        Style::Academic,
        26.8,
        771.8,
        181.1,
        301.9,
    ),
    mark(
        "Grand Avenue storefronts",
        Style::Shop,
        342.1,
        583.9,
        154.3,
        496.4,
    ),
    mark("Cougar Plaza", Style::Tree, 734.6, 674.5, 80.5, 73.8),
    mark(
        "Shiki Hibachi Sushi",
        Style::Shiki,
        748.0,
        1020.0,
        110.7,
        97.3,
    ),
    mark(
        "Rico's Public House",
        Style::Shop,
        872.1,
        1020.0,
        114.0,
        97.3,
    ),
    mark("Neill's Flowers", Style::Shop, 1006.3, 1016.7, 97.3, 100.6),
    mark(
        "Main Street north storefronts",
        Style::Shop,
        1123.7,
        1016.7,
        405.9,
        100.6,
    ),
    mark("Audian Theatre", Style::Shop, 2193.7, 956.3, 87.2, 161.0),
    mark(
        "Pine Street north storefronts",
        Style::Shop,
        2301.0,
        1013.3,
        389.1,
        104.0,
    ),
    mark(
        "Brelsford WSU Visitor Center",
        Style::Visitor,
        3055.8,
        1184.4,
        120.8,
        130.8,
    ),
    mark(
        "Historic Main Street west block",
        Style::Shop,
        338.8,
        1264.9,
        167.7,
        211.3,
    ),
    mark("Black Cypress", Style::Shop, 862.1, 1281.6, 147.6, 144.2),
    mark(
        "Main Street south storefronts",
        Style::Shop,
        1023.1,
        1281.6,
        503.1,
        147.6,
    ),
    mark(
        "Main Street east block",
        Style::Shop,
        1700.6,
        1301.8,
        379.0,
        144.2,
    ),
    mark("Pups & Cups", Style::Shop, 1952.2, 1486.3, 127.5, 144.2),
    mark(
        "Paradise Street west block",
        Style::Shop,
        677.6,
        1553.3,
        161.0,
        137.5,
    ),
    mark("Hotel McCoy", Style::Academic, 2522.4, 1590.2, 137.5, 157.7),
    mark(
        "Paradise Creek Brewery",
        Style::Shop,
        1361.8,
        1895.5,
        157.7,
        161.0,
    ),
    mark(
        "Paradise Street south block",
        Style::Shop,
        1707.3,
        1908.9,
        365.6,
        150.9,
    ),
    mark(
        "Riverwalk depot shops",
        Style::Shop,
        1707.3,
        687.9,
        150.9,
        87.2,
    ),
    mark("Roost", Style::Shop, 2676.7, 1348.7, 100.6, 107.3),
    mark(
        "Main Street corner block",
        Style::Academic,
        2200.4,
        1321.9,
        130.8,
        278.4,
    ),
];
const DOWNTOWN_PAVEMENT: &[Rect] = &[
    rect(530.0, 272.0, 140.9, 1851.6),
    rect(0.0, 1137.4, 2901.5, 107.3),
    rect(1556.4, 607.4, 114.0, 1516.1),
    rect(2093.1, 909.3, 93.9, 875.5),
    rect(664.2, 1774.7, 1747.6, 100.6),
    rect(2874.6, 1083.7, 117.4, 201.3),
    rect(2790.0, 1251.5, 85.0, 167.7),
    rect(2790.0, 1419.2, 85.0, 334.3),
    rect(2411.8, 1753.5, 463.2, 100.0),
    rect(670.9, 583.9, 868.8, 87.2),
];
pub const RIVER_BLOCKS: &[Rect] = &[
    rect(1264.6, 272.0, 147.6, 83.9),
    rect(1412.2, 332.4, 140.9, 124.1),
    rect(1670.4, 486.7, 194.5, 104.0),
    rect(1865.0, 567.2, 228.1, 110.7),
    rect(2187.0, 684.6, 194.5, 120.8),
    rect(2381.6, 694.6, 187.79, 97.3),
    rect(2569.4, 624.2, 187.7, 110.7),
    rect(2757.2, 553.8, 201.3, 107.3),
    rect(2958.5, 463.2, 241.5, 117.4),
];
pub fn contains(r: Rect, p: Vec2) -> bool {
    p.x >= r.x && p.y >= r.y && p.x <= r.x + r.w && p.y <= r.y + r.h
}
pub fn intersects(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}
pub fn field_road(x: f32) -> f32 {
    super::environment::road_y(x * 0.5) * 2.0
}
pub fn field_edge(base: f32, x: f32) -> f32 {
    super::environment::field_edge(base, x * 0.5) * 2.0
}
pub fn grass(stage: Stage, p: Vec2) -> bool {
    if stage == Stage::Fields {
        (p.y - field_road(p.x)).abs() > 70.0
    } else {
        !stage.pavement().iter().any(|r| contains(*r, p))
            && !(stage == Stage::Campus
                && (contains(CAMPUS_FIELD, p) || campus_stadium_distance(p) <= 42.))
            && !(stage == Stage::Downtown && RIVER_BLOCKS.iter().any(|r| contains(*r, p)))
    }
}
pub fn wheat(stage: Stage, p: Vec2) -> bool {
    stage == Stage::Fields
        && ((p.y >= field_edge(210.0, p.x) && p.y < field_edge(420.0, p.x))
            || (p.y >= field_edge(660.0, p.x) && p.y < field_edge(910.0, p.x)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_maps_have_clear_spawn_and_nonoverlapping_scenery() {
        for stage in [Stage::Fields, Stage::Campus, Stage::Downtown] {
            let scenery = stage.obstacles();
            assert!(scenery.len() > 10);
            for (i, a) in scenery.iter().enumerate() {
                let r = a.bounds;
                assert!(r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= 3200.0 && r.y + r.h <= 2400.0);
                assert!(!contains(r, stage.spawn_point(vec2(3200., 2400.))));
                for b in &scenery[i + 1..] {
                    assert!(
                        !intersects(r, b.bounds),
                        "{:?}: {:?} {:?}",
                        stage,
                        r,
                        b.bounds
                    );
                }
            }
        }
    }
    #[test]
    fn stage_rosters_and_bosses_are_distinct() {
        assert_eq!(Stage::Fields.regular(2, 1), EnemyKind::Coyote);
        assert_eq!(Stage::Campus.regular(2, 1), EnemyKind::Husky);
        assert_eq!(Stage::Downtown.regular(2, 1), EnemyKind::Police);
        assert_eq!(Stage::Fields.boss(10), Some(EnemyKind::HarvestReaper));
        assert_eq!(Stage::Campus.boss(10), Some(EnemyKind::MascotBoss));
        assert_eq!(Stage::Downtown.boss(10), Some(EnemyKind::KegKing));
    }
    #[test]
    fn paved_areas_and_river_do_not_grow_grass() {
        assert!(!grass(
            Stage::Campus,
            Stage::Campus.spawn_point(vec2(3200., 2400.))
        ));
        assert!(!grass(
            Stage::Downtown,
            Stage::Downtown.spawn_point(vec2(3200., 2400.))
        ));
        assert!(grass(Stage::Fields, vec2(1600.0, 350.0)));
    }
}

#[cfg(test)]
#[test]
fn palouse_ten_minute_schedule_regression() {
    assert_eq!(super::enemy::RUN_SECONDS, 600.0);
    for stage in [Stage::Fields, Stage::Campus, Stage::Downtown] {
        for minute in [3, 6, 10] {
            assert!(stage.boss(minute).is_some());
        }
        for minute in [5, 9, 15] {
            assert!(stage.boss(minute).is_none());
        }
    }
}

#[cfg(test)]
mod palouse_random_spawn_v016_tests {
    use super::*;
    #[test]
    fn random_spawn_samples_are_clear_and_varied() {
        for stage in [Stage::Campus, Stage::Downtown, Stage::Fields] {
            let player = vec2(1600.0, 1200.0);
            let arena = vec2(3200.0, 2400.0);
            let mut samples = Vec::new();
            for n in 0..48 {
                let p = stage
                    .spawn_near(player, arena, n, 18.0)
                    .expect("clear spawn");
                assert!(p.distance(player) >= 389.9);
                assert!(p.x >= 18.0 && p.y >= 18.0 && p.x <= 3182.0 && p.y <= 2382.0);
                for o in stage.obstacles() {
                    let r = o.bounds;
                    assert!(!contains(
                        Rect::new(r.x - 18.0, r.y - 18.0, r.w + 36.0, r.h + 36.0),
                        p
                    ));
                }
                samples.push((p.x.to_bits(), p.y.to_bits()));
            }
            samples.sort();
            samples.dedup();
            assert!(samples.len() >= 24);
        }
    }
}

#[cfg(test)]
mod palouse_v019_map_tests {
    use super::*;
    fn bounds(stage: Stage, name: &str) -> Rect {
        stage
            .landmarks()
            .iter()
            .find(|l| l.name.contains(name))
            .unwrap()
            .bounds
    }
    #[test]
    fn real_world_landmark_order_and_open_spawn() {
        let bryan = bounds(Stage::Campus, "Bryan Hall");
        let thompson = bounds(Stage::Campus, "Thompson Hall");
        let library = bounds(Stage::Campus, "Holland Library");
        let cub = bounds(Stage::Campus, "CUB");
        let stadium = bounds(Stage::Campus, "Martin Stadium");
        let museum = bounds(Stage::Campus, "Jordan Schnitzer");
        assert!(
            thompson.x < bryan.x && bryan.x < library.x && library.x < cub.x && cub.x < stadium.x
        );
        assert!(cub.y > stadium.y && museum.y > cub.y + cub.h);
        let shiki = bounds(Stage::Downtown, "Shiki");
        let ricos = bounds(Stage::Downtown, "Rico");
        let audian = bounds(Stage::Downtown, "Audian");
        let visitor = bounds(Stage::Downtown, "Visitor Center");
        assert!(shiki.x < ricos.x && ricos.x < audian.x && audian.x < visitor.x);
        for stage in [Stage::Campus, Stage::Downtown] {
            assert!(
                !stage
                    .obstacles()
                    .iter()
                    .any(|o| contains(o.bounds, stage.spawn_point(vec2(3200., 2400.))))
            );
        }
    }
}

#[cfg(test)]
#[test]
fn palouse_v021_scaled_map_matches_collision_and_clear_start() {
    for s in [Stage::Campus, Stage::Downtown] {
        let arena = vec2(4800., 3600.);
        let start = s.spawn_point(arena);
        let base = s.obstacles();
        let scaled = s.obstacles_for_size(arena);
        assert_eq!(base.len(), scaled.len());
        for (a, b) in base.iter().zip(&scaled) {
            assert!((b.bounds.w - a.bounds.w * 1.5).abs() < 0.01);
            assert!(!contains(
                Rect::new(
                    b.bounds.x - 13.,
                    b.bounds.y - 13.,
                    b.bounds.w + 26.,
                    b.bounds.h + 26.
                ),
                start
            ));
        }
    }
}

#[cfg(test)]
#[test]
fn palouse_v024_vehicle_lanes_clear_of_buildings() {
    for stage in [Stage::Campus, Stage::Downtown] {
        for (i, r) in stage.pavement().iter().enumerate() {
            if !stage.is_vehicle_lane(i) {
                continue;
            }
            for l in stage.landmarks() {
                assert!(!intersects(*r, l.bounds), "{:?}: {}", stage, l.name);
            }
        }
    }
}

#[cfg(test)]
#[test]
fn campus_mall_is_a_walkable_pedestrian_plaza_with_small_skylight() {
    let s = Stage::Campus;
    assert!(!s.is_vehicle_lane(5));
    assert!(!s.is_vehicle_lane(6));
    let skylight = s
        .landmarks()
        .iter()
        .find(|l| l.name == "Terrell Library")
        .unwrap()
        .bounds;
    assert!(skylight.w <= 60. && skylight.h <= 60.);
    assert!(contains(
        TERRELL_COURTYARD,
        vec2(skylight.x + skylight.w / 2., skylight.y + skylight.h / 2.)
    ));
    for x in (870..2430).step_by(20) {
        let p = vec2(x as f32, 1012.);
        assert!(!grass(s, p));
        assert!(
            !s.obstacles().iter().any(|o| contains(o.bounds, p)),
            "mall blocked at {x}"
        );
    }
    assert!(!grass(s, vec2(1640., 550.)));
    assert!(!grass(s, CAMPUS_STADIUM_WAY[3]));
}
