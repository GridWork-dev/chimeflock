//! District layout from `content/tuning/layout/*.toml`. The build embeds the
//! tracked files as [`EMBEDDED`]. Courts are built from a [`Layout`] that a
//! run carries, so an edited file changes collision only from the next run.
//! Places, rings, lantern gates and the world box are read from the built
//! files through constants, which the client draws from too: what is drawn
//! and what the rules use can never disagree.
//!
//! The court builders keep the structure (order, mirroring, rows); the files
//! hold every number. Each builder pushes solids in a fixed order, so the
//! shipped files give bit-identical courts.
use crate::tuning::{self, Error};
use glam::Vec3;

/// Ranges shared by every position and box.
const FAR: f32 = 60.;
const SMALL: f32 = 0.001;
const LARGE: f32 = 100.;

crate::tuning_tables! {
    /// Render-only. One run uses the same snapshot for the view and mirror.
    #[derive(Copy)]
    Lighting {
        horizon: [f32;3] = list(-1.,1.),
        wash: [f32;4] = list(-1.,1.),
        count: u8 = number(0,3),
        positions: [[f32;3];3] = grid(-FAR,FAR),
        colours: [[f32;3];3] = grid(0.,8.),
        radius: [f32;3] = list(0.05,20.),
        spacing: [f32;3] = list(0.1,60.),
    }
    /// An axis-aligned box. Under `[mirrored]` it also repeats at -x.
    #[derive(Copy)]
    Block {
        center: [f32; 3] = list(-FAR, FAR),
        size: [f32; 3] = list(SMALL, LARGE),
    }
    /// A free-flight ring. A pass must cross its plane inside the hoop.
    #[derive(Copy)]
    Ring {
        center: [f32; 3] = list(-FAR, FAR),
        normal: [f32; 3] = list(-1., 1.),
    }

    #[derive(Copy)]
    World { bounds: WorldBounds = table(), arch: WorldArch = table() }
    #[derive(Copy)]
    WorldBounds {
        half_width: f32 = number(5., FAR),
        half_depth: f32 = number(5., FAR),
        ceiling: f32 = number(3., FAR),
    }
    #[derive(Copy)]
    WorldArch {
        gate: [f32; 3] = list(-FAR, FAR),
        open_clearance: f32 = number(0.5, 20.),
    }

    #[derive(Copy)]
    Square {
        lighting: Lighting = table(),
        place: SquarePlace = table(),
        ring: SquareRing = table(),
        deck: SquareDeck = table(),
        mirrored: SquareMirrored = table(),
        steps: SquareSteps = table(),
        ox_body: SquareOxBody = table(),
    }
    #[derive(Copy)]
    SquarePlace {
        spawn: [f32; 3] = list(-FAR, FAR),
        journey_spawn: [f32; 3] = list(-FAR, FAR),
        ox: [f32; 3] = list(-FAR, FAR),
        kite: [f32; 3] = list(-FAR, FAR),
        replay: [f32; 3] = list(-FAR, FAR),
        double: [f32; 3] = list(-FAR, FAR),
        bow_mark: [f32; 3] = list(-FAR, FAR),
    }
    /// Scored in this order; six rings fill the chime bits.
    #[derive(Copy)]
    SquareRing {
        approach: Ring = table(),
        over_deck: Ring = table(),
        by_ox: Ring = table(),
        north_west: Ring = table(),
        high_west: Ring = table(),
        west_terrace: Ring = table(),
    }
    #[derive(Copy)]
    SquareDeck {
        top: f32 = number(0.5, 20.),
        z: f32 = number(-FAR, FAR),
        size: [f32; 3] = list(SMALL, LARGE),
    }
    #[derive(Copy)]
    SquareMirrored { pier: Block = table(), tower: Block = table(), terrace: Block = table() }
    #[derive(Copy)]
    SquareSteps {
        count: u8 = number(1, 20),
        first_x: f32 = number(-FAR, FAR),
        run: f32 = number(0.1, 5.),
        rise: f32 = number(0.01, 1.),
        z: f32 = number(-FAR, FAR),
        depth: f32 = number(SMALL, LARGE),
    }
    #[derive(Copy)]
    SquareOxBody { lift: f32 = number(0., 10.), size: [f32; 3] = list(SMALL, LARGE) }

    #[derive(Copy)]
    Aviary {
        lighting: Lighting = table(),
        place: AviaryPlace = table(),
        solid: AviarySolid = table(),
        mirrored: AviaryMirrored = table(),
        rail_posts: AviaryRailPosts = table(),
        side_gate_post: AviarySideGatePost = table(),
    }
    #[derive(Copy)]
    AviaryPlace {
        spawn: [f32; 3] = list(-FAR, FAR),
        sill: [f32; 3] = list(-FAR, FAR),
        perch: [f32; 3] = list(-FAR, FAR),
        strips: [[f32; 3]; 2] = grid(-FAR, FAR),
        side_gate: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    AviarySolid {
        arch_deck: Block = table(),
        post: Block = table(),
        bench: Block = table(),
        perch_block: Block = table(),
        side_lintel: Block = table(),
    }
    #[derive(Copy)]
    AviaryMirrored {
        arch_pier: Block = table(),
        gallery: Block = table(),
        gallery_roof: Block = table(),
        rail: Block = table(),
    }
    #[derive(Copy)]
    AviaryRailPosts {
        count: u8 = number(0, 40),
        x: f32 = number(-FAR, FAR),
        y: f32 = number(-FAR, FAR),
        first_z: f32 = number(-FAR, FAR),
        spacing: f32 = number(0.1, 20.),
        size: [f32; 3] = list(SMALL, LARGE),
    }
    #[derive(Copy)]
    AviarySideGatePost {
        center: [f32; 3] = list(-FAR, FAR),
        offset: f32 = number(0., 20.),
        size: [f32; 3] = list(SMALL, LARGE),
    }

    #[derive(Copy)]
    Street {
        lighting: Lighting = table(),
        place: StreetPlace = table(),
        lantern: StreetLantern = table(),
        solid: StreetSolid = table(),
        mirrored: StreetMirrored = table(),
        canopy: StreetCanopy = table(),
    }
    #[derive(Copy)]
    StreetPlace {
        spawn: [f32; 3] = list(-FAR, FAR),
        awning: [f32; 3] = list(-FAR, FAR),
        shell: [f32; 3] = list(-FAR, FAR),
        toy: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    StreetLantern {
        gates: [[f32; 3]; 7] = grid(-FAR, FAR),
        finish: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    StreetSolid { arch_deck: Block = table() }
    #[derive(Copy)]
    StreetMirrored {
        arch_pier: Block = table(),
        shopfront: Block = table(),
        counter: Block = table(),
        shop_roof: Block = table(),
    }
    /// Given by its corners, as the awning frame was drawn.
    #[derive(Copy)]
    StreetCanopy { min: [f32; 3] = list(-FAR, FAR), max: [f32; 3] = list(-FAR, FAR) }

    #[derive(Copy)]
    Garden {
        lighting: Lighting = table(),
        place: GardenPlace = table(),
        solid: GardenSolid = table(),
        mirrored: GardenMirrored = table(),
        cloister: GardenCloister = table(),
    }
    #[derive(Copy)]
    GardenPlace {
        spawn: [f32; 3] = list(-FAR, FAR),
        shoal: [f32; 3] = list(-FAR, FAR),
        carp_gates: [[f32; 3]; 2] = grid(-FAR, FAR),
        reed: [f32; 3] = list(-FAR, FAR),
        lotus: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    GardenSolid { arch_deck: Block = table(), pillar: Block = table() }
    #[derive(Copy)]
    GardenMirrored {
        arch_pier: Block = table(),
        screen_wall: Block = table(),
        gate_pier: Block = table(),
    }
    #[derive(Copy)]
    GardenCloister {
        centers: [[f32; 3]; 4] = grid(-FAR, FAR),
        size: [f32; 3] = list(SMALL, LARGE),
    }

    #[derive(Copy)]
    Canal {
        lighting: Lighting = table(),
        place: CanalPlace = table(),
        quay: CanalQuay = table(),
        shops: CanalShops = table(),
        lantern: CanalLantern = table(),
        solid: CanalSolid = table(),
        mirrored: CanalMirrored = table(),
        bridge_rail: CanalBridgeRail = table(),
        corner_post: CanalCornerPost = table(),
        quay_post: CanalQuayPost = table(),
        shop_eave: CanalShopEave = table(),
        shop_roof: CanalShopRoof = table(),
        boats: CanalBoats = table(),
    }
    #[derive(Copy)]
    CanalPlace {
        spawn: [f32; 3] = list(-FAR, FAR),
        upstream_spawn: [f32; 3] = list(-FAR, FAR),
        bridge: [f32; 3] = list(-FAR, FAR),
        paper: [f32; 3] = list(-FAR, FAR),
        fish: [f32; 3] = list(-FAR, FAR),
        far_bank: [f32; 3] = list(-FAR, FAR),
        crown: [f32; 3] = list(-FAR, FAR),
        edge: [f32; 3] = list(-FAR, FAR),
        sign: [f32; 3] = list(-FAR, FAR),
        balcony: [f32; 2] = list(-FAR, FAR),
        balcony_bay: f32 = number(-10., 10.),
        lower: [f32; 2] = list(-FAR, FAR),
        lower_bay: f32 = number(-10., 10.),
        loom: [f32; 3] = list(-FAR, FAR),
        ferry: [f32; 3] = list(-FAR, FAR),
        landing: [f32; 3] = list(-FAR, FAR),
        dock: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    CanalQuay {
        span: f32 = number(1., 20.),
        ends: [f32; 2] = list(-FAR, FAR),
        lights: [f32; 6] = list(-FAR, FAR),
        rail_end: f32 = number(0., 20.),
        corner_lamp: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    CanalShops {
        count: u8 = number(1, 20),
        x: f32 = number(-FAR, FAR),
        eave: f32 = number(1., 20.),
        eave_swing: f32 = number(0., 5.),
        eave_phase: f32 = number(-10., 10.),
    }
    #[derive(Copy)]
    CanalLantern {
        gates: [[f32; 3]; 8] = grid(-FAR, FAR),
        finish: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    CanalSolid { arch_deck: Block = table(), bridge_deck: Block = table() }
    #[derive(Copy)]
    CanalMirrored {
        arch_pier: Block = table(),
        bridge_pier: Block = table(),
        gate_tower: Block = table(),
    }
    #[derive(Copy)]
    CanalBridgeRail {
        reach: f32 = number(0., FAR),
        y: f32 = number(-FAR, FAR),
        z: f32 = number(-FAR, FAR),
        size: [f32; 2] = list(SMALL, LARGE),
    }
    #[derive(Copy)]
    CanalCornerPost { rise: f32 = number(0., 20.), size: [f32; 3] = list(SMALL, LARGE) }
    #[derive(Copy)]
    CanalQuayPost { y: f32 = number(-FAR, FAR), size: [f32; 3] = list(SMALL, LARGE) }
    #[derive(Copy)]
    CanalShopEave {
        x: f32 = number(-FAR, FAR),
        rise: f32 = number(-5., 5.),
        size: [f32; 2] = list(SMALL, LARGE),
    }
    #[derive(Copy)]
    CanalShopRoof {
        rows: u8 = number(0, 10),
        x: f32 = number(-FAR, FAR),
        step_x: f32 = number(-5., 5.),
        width: f32 = number(SMALL, LARGE),
        rise: f32 = number(0., 10.),
        step_rise: f32 = number(-5., 5.),
    }
    #[derive(Copy)]
    CanalBoats {
        centers: [[f32; 3]; 3] = grid(-FAR, FAR),
        stagger: f32 = number(-10., 10.),
        size: [f32; 3] = list(SMALL, LARGE),
    }

    #[derive(Copy)]
    Opera {
        lighting: Lighting = table(),
        place: OperaPlace = table(),
        race: OperaRace = table(),
        solid: OperaSolid = table(),
        mirrored: OperaMirrored = table(),
        columns: OperaColumns = table(),
        sister_seat: OperaSisterSeat = table(),
        case_posts: OperaCasePosts = table(),
        stand_rail: OperaStandRail = table(),
    }
    #[derive(Copy)]
    OperaPlace {
        spawn: [f32; 3] = list(-FAR, FAR),
        exit: [f32; 3] = list(-FAR, FAR),
        east: [f32; 3] = list(-FAR, FAR),
        west: [f32; 3] = list(-FAR, FAR),
        lip: f32 = number(0., 10.),
        sisters: [f32; 3] = list(-FAR, FAR),
        wing: [f32; 3] = list(-FAR, FAR),
        vanes: [[f32; 3]; 3] = grid(-FAR, FAR),
        stand: [f32; 3] = list(-FAR, FAR),
        shoal: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    OperaRace {
        start: [f32; 3] = list(-FAR, FAR),
        gates: [[f32; 3]; 3] = grid(-FAR, FAR),
        finish: [f32; 3] = list(-FAR, FAR),
        cradle: [f32; 3] = list(-FAR, FAR),
        eye: [f32; 3] = list(-FAR, FAR),
        turn: [f32; 3] = list(-FAR, FAR),
        seam: [f32; 3] = list(-FAR, FAR),
    }
    #[derive(Copy)]
    OperaSolid {
        back_wall: Block = table(),
        front_wall: Block = table(),
        balcony: Block = table(),
        flies: Block = table(),
        door_step: Block = table(),
        prompter_case: Block = table(),
        case_lid: Block = table(),
    }
    #[derive(Copy)]
    OperaMirrored {
        side_wall: Block = table(),
        low_gallery: Block = table(),
        high_gallery: Block = table(),
        proscenium: Block = table(),
    }
    #[derive(Copy)]
    OperaColumns {
        x: f32 = number(-FAR, FAR),
        y: f32 = number(-FAR, FAR),
        z: [f32; 5] = list(-FAR, FAR),
        size: [f32; 3] = list(SMALL, LARGE),
    }
    #[derive(Copy)]
    OperaSisterSeat {
        x: f32 = number(-FAR, FAR),
        y: f32 = number(-FAR, FAR),
        size: [f32; 3] = list(SMALL, LARGE),
    }
    #[derive(Copy)]
    OperaCasePosts {
        x: [f32; 2] = list(-FAR, FAR),
        z: [f32; 2] = list(-FAR, FAR),
        y: f32 = number(-FAR, FAR),
        size: [f32; 3] = list(SMALL, LARGE),
    }
    #[derive(Copy)]
    OperaStandRail { offset: [f32; 3] = list(-5., 5.), size: [f32; 3] = list(SMALL, LARGE) }
}

pub const WORLD: World = include!(concat!(env!("OUT_DIR"), "/layout_world.rs"));
macro_rules! district_layouts {
    ($($name:ident $file:ident $constant:ident $code:literal $scene:ident $theme:ident,)*) => {
        $(pub const $constant: $name =
            include!(concat!(env!("OUT_DIR"), "/layout_", stringify!($file), ".rs"));)*
        /// A run keeps one snapshot across every arch.
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Layout { $(pub $file: $name,)* }
        pub const EMBEDDED: Layout = Layout { $($file: $constant,)* };

        pub const FILES: [&str; 1 + [$($code,)*].len()] = ["world.toml", $(concat!(stringify!($file), ".toml"),)*];
        pub const SOURCES: [(&str, &str); FILES.len()] = [
            ("world.toml", include_str!("../../../../content/tuning/layout/world.toml")),
            $((
                concat!(stringify!($file), ".toml"),
                include_str!(concat!("../../../../content/tuning/layout/", stringify!($file), ".toml")),
            ),)*
        ];

        impl super::journey::Place {
            pub const fn code(self) -> u8 {
                match self { $(Self::$name => $code,)* }
            }
            pub const fn from_code(code: u8) -> Option<Self> {
                match code { $($code => Some(Self::$name),)* _ => None }
            }
            pub const fn file(self) -> &'static str {
                match self { $(Self::$name => concat!(stringify!($file), ".toml"),)* }
            }
            pub fn lighting(self, l: &Layout) -> Lighting {
                match self { $(Self::$name => l.$file.lighting,)* }
            }
        }

        fn read_districts(sources: &[(&str, &str); FILES.len()], world: &World)
            -> Result<Layout, (String, Error)>
        {
            let [_, $($file,)*] = sources;
            Ok(Layout {
                $($file: $name::parse($file.1, world).map_err(|e| ($file.0.to_owned(), e))?,)*
            })
        }
    };
}
crate::districts!(district_layouts);

impl Default for Layout {
    fn default() -> Self {
        EMBEDDED
    }
}

pub const fn v(a: [f32; 3]) -> Vec3 {
    Vec3::from_array(a)
}

fn check(ok: bool, key: &str, message: &str) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error::at(0, Some(key), message))
    }
}

/// Positions must lie inside the world box. The floor is y = 0.
fn inside(key: &str, at: [f32; 3], world: &WorldBounds) -> Result<(), Error> {
    check(
        at[0].abs() <= world.half_width
            && at[2].abs() <= world.half_depth
            && (0.0..=world.ceiling).contains(&at[1]),
        key,
        "lies outside the world bounds",
    )
}

impl Lighting {
    fn validate(&self, b: &WorldBounds) -> Result<(), Error> {
        for (i, &p) in self.positions.iter().enumerate() {
            inside(&format!("lighting.positions.{i}"), p, b)?;
        }
        Ok(())
    }
}

impl World {
    pub fn parse(source: &str) -> Result<Self, Error> {
        let world: Self = tuning::read(source)?;
        inside("arch.gate", world.arch.gate, &world.bounds)?;
        Ok(world)
    }
}

impl Square {
    /// Parse an edited `square.toml` and check it against the world box.
    pub fn parse(source: &str, world: &World) -> Result<Self, Error> {
        let square: Self = tuning::read(source)?;
        let b = &world.bounds;
        square.lighting.validate(b)?;
        for (name, ring) in square.ring.all_named() {
            inside(&format!("ring.{name}.center"), ring.center, b)?;
            let n = v(ring.normal);
            check(
                n.length() > 0.5,
                &format!("ring.{name}.normal"),
                "must point somewhere",
            )?;
        }
        let p = &square.place;
        for (name, at) in [
            ("place.spawn", p.spawn),
            ("place.journey_spawn", p.journey_spawn),
            ("place.ox", p.ox),
            ("place.kite", p.kite),
            ("place.replay", p.replay),
            ("place.double", p.double),
            ("place.bow_mark", p.bow_mark),
        ] {
            inside(name, at, b)?;
        }
        Ok(square)
    }
}

impl SquareRing {
    pub const fn all(&self) -> [Ring; 6] {
        [
            self.approach,
            self.over_deck,
            self.by_ox,
            self.north_west,
            self.high_west,
            self.west_terrace,
        ]
    }
    pub(crate) fn all_named(&self) -> [(&'static str, Ring); 6] {
        [
            ("approach", self.approach),
            ("over_deck", self.over_deck),
            ("by_ox", self.by_ox),
            ("north_west", self.north_west),
            ("high_west", self.high_west),
            ("west_terrace", self.west_terrace),
        ]
    }
}

macro_rules! district_parse {
    ($($t:ident: $($key:literal => $at:expr),* ;)*) => {$(
        impl $t {
            /// Parse an edited file and check every place, gate and race mark
            /// against the world box.
            pub fn parse(source: &str, world: &World) -> Result<Self, Error> {
                let d: Self = tuning::read(source)?;
                let b = &world.bounds;
                d.lighting.validate(b)?;
                $( inside($key, ($at)(&d), b)?; )*
                Ok(d)
            }
        }
    )*};
}

district_parse! {
    Aviary:
        "place.spawn" => |d: &Aviary| d.place.spawn,
        "place.sill" => |d: &Aviary| d.place.sill,
        "place.perch" => |d: &Aviary| d.place.perch,
        "place.strips.0" => |d: &Aviary| d.place.strips[0],
        "place.strips.1" => |d: &Aviary| d.place.strips[1],
        "place.side_gate" => |d: &Aviary| d.place.side_gate;
    Street:
        "place.spawn" => |d: &Street| d.place.spawn,
        "place.awning" => |d: &Street| d.place.awning,
        "place.shell" => |d: &Street| d.place.shell,
        "place.toy" => |d: &Street| d.place.toy,
        "lantern.finish" => |d: &Street| d.lantern.finish;
    Garden:
        "place.spawn" => |d: &Garden| d.place.spawn,
        "place.shoal" => |d: &Garden| d.place.shoal,
        "place.carp_gates.0" => |d: &Garden| d.place.carp_gates[0],
        "place.carp_gates.1" => |d: &Garden| d.place.carp_gates[1],
        "place.reed" => |d: &Garden| d.place.reed,
        "place.lotus" => |d: &Garden| d.place.lotus;
    Canal:
        "place.spawn" => |d: &Canal| d.place.spawn,
        "place.upstream_spawn" => |d: &Canal| d.place.upstream_spawn,
        "place.bridge" => |d: &Canal| d.place.bridge,
        "place.paper" => |d: &Canal| d.place.paper,
        "place.fish" => |d: &Canal| d.place.fish,
        "place.far_bank" => |d: &Canal| d.place.far_bank,
        "place.crown" => |d: &Canal| d.place.crown,
        "place.edge" => |d: &Canal| d.place.edge,
        "place.sign" => |d: &Canal| d.place.sign,
        "place.loom" => |d: &Canal| d.place.loom,
        "place.ferry" => |d: &Canal| d.place.ferry,
        "place.landing" => |d: &Canal| d.place.landing,
        "place.dock" => |d: &Canal| d.place.dock,
        "lantern.finish" => |d: &Canal| d.lantern.finish;
    Opera:
        "place.spawn" => |d: &Opera| d.place.spawn,
        "place.exit" => |d: &Opera| d.place.exit,
        "place.east" => |d: &Opera| d.place.east,
        "place.west" => |d: &Opera| d.place.west,
        "place.sisters" => |d: &Opera| d.place.sisters,
        "place.wing" => |d: &Opera| d.place.wing,
        "place.vanes.0" => |d: &Opera| d.place.vanes[0],
        "place.vanes.1" => |d: &Opera| d.place.vanes[1],
        "place.vanes.2" => |d: &Opera| d.place.vanes[2],
        "place.stand" => |d: &Opera| d.place.stand,
        "place.shoal" => |d: &Opera| d.place.shoal,
        "race.start" => |d: &Opera| d.race.start,
        "race.gates.0" => |d: &Opera| d.race.gates[0],
        "race.gates.1" => |d: &Opera| d.race.gates[1],
        "race.gates.2" => |d: &Opera| d.race.gates[2],
        "race.finish" => |d: &Opera| d.race.finish,
        "race.cradle" => |d: &Opera| d.race.cradle,
        "race.eye" => |d: &Opera| d.race.eye,
        "race.turn" => |d: &Opera| d.race.turn,
        "race.seam" => |d: &Opera| d.race.seam;
}

/// Lantern gates must sit inside the world box too.
fn gates_inside<const N: usize>(gates: &[[f32; 3]; N], world: &World) -> Result<(), Error> {
    for (i, at) in gates.iter().enumerate() {
        inside(&format!("lantern.gates.{i}"), *at, &world.bounds)?;
    }
    Ok(())
}

impl Layout {
    /// Parse every district file, given as `(file name, source)` pairs in
    /// [`FILES`] order. The world file comes first; the others are checked
    /// against its box, then every court is built and checked
    /// ([`Layout::check`]). Any error names the file and the key.
    pub fn parse(sources: &[(&str, &str); FILES.len()]) -> Result<(World, Self), (String, Error)> {
        fn fail(name: &str) -> impl Fn(Error) -> (String, Error) + '_ {
            move |e| (name.to_owned(), e)
        }
        let world = World::parse(sources[0].1).map_err(fail(sources[0].0))?;
        let layout = read_districts(sources, &world)?;
        gates_inside(&layout.street.lantern.gates, &world).map_err(fail("street.toml"))?;
        gates_inside(&layout.canal.lantern.gates, &world).map_err(fail("canal.toml"))?;
        layout.check(&world)?;
        Ok((world, layout))
    }
}

mod built;
pub use built::problems;

#[cfg(test)]
mod tests;
