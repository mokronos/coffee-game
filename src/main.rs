mod anim;
mod bag;
mod bedtime;
mod belts;
mod chart;
mod controls;
mod decorate;
#[cfg(feature = "dev")]
mod demo;
mod discoveries;
mod fx;
mod games;
mod guests;
mod home;
mod hud;
mod interact;
mod light;
mod list;
mod matter;
mod menu;
mod mirror;
mod notebook;
mod paper;
mod player;
mod prompt;
mod quiet;
mod save;
mod settings;
mod skills;
mod sky;
mod sound;
mod story;
mod stream;
mod talk;
mod title;
mod together;
mod tools;
mod touch;
mod typing;
mod ui;
mod wardrobe;
mod weather;
mod world;

use bevy::{
    camera::ScalingMode,
    prelude::*,
    render::{
        RenderPlugin,
        settings::{MemoryHints, WgpuFeatures, WgpuSettings},
    },
    window::WindowResolution,
};
use coffee_text::tr;
use coffee_sim::{game::Game, skills::Stat, story::Wish};

use save::Opened;
use talk::{Face, Talk};
use together::{Happened, Happening, Party, governs, is_alive};

pub const VIEW: Vec2 = Vec2::new(480.0, 270.0);

/// What the player is doing. The valley stands still in every mode but `World`, unless a friend is out there.
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    #[default]
    Loading,
    Title,
    Story,
    World,
    Paused,
    Talk,
    /// Alma's notebook.
    Notebook,
    /// The big map.
    Chart,
    Market,
    Board,
    /// What is in the chests.
    Chest,
    /// Asleep, and the morning after.
    Night,
    Decorate,
    Pick,
    Wash,
    Roast,
    /// The coffee bench, and its tools from close up.
    Bench,
    Grind,
    Lever,
    Sand,
    Drip,
    Steam,
    Toss,
    Pour,
    /// Choosing a cup, then shaping it.
    Potter,
    Throw,
    /// Choosing furniture, then hammering it together.
    Carpenter,
    Hammer,
    /// Choosing what to forge, then hammering it into shape.
    Smithy,
    Forge,
    /// The great tree and the small ones.
    Skills,
    /// Choosing what the player looks like.
    Mirror,
}

impl Mode {
    /// Whether nothing of the valley can be seen behind it.
    pub fn hides_valley(self) -> bool {
        use Mode::*;
        matches!(self, Pick | Wash | Roast | Bench | Grind | Lever | Sand | Drip | Steam | Toss | Pour | Throw | Hammer | Forge | Skills | Mirror)
    }
}

#[derive(Resource, Deref, DerefMut)]
pub struct Play(pub Game);

/// The camera of the player.
#[derive(Component)]
pub struct Eye;

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins.set(ImagePlugin::default_nearest()).set(graphics()).set(WindowPlugin {
            primary_window: Some(Window {
                title: title::NAME.into(),
                name: Some("coffee-game".into()),
                resolution: WindowResolution::from((1440, 810)),
                ..default()
            }),
            ..default()
        }),
    )
    .insert_resource(ClearColor(Color::srgb_u8(0x1d, 0x3b, 0x34)))
    .init_state::<Mode>()
    .add_systems(PreStartup, setup)
    .add_systems(PostStartup, |mut next: ResMut<NextState<Mode>>| next.set(Mode::Title))
    .add_systems(OnExit(Mode::Title), tidy_up)
    .add_systems(OnExit(Mode::Night), tidy_up)
    .init_resource::<Dreams>()
    .add_observer(|_: On<Opened>, mut dreams: ResMut<Dreams>| dreams.0.clear())
    .add_systems(Update, pass_time.run_if(is_alive))
    .add_plugins((anim::plugin, ui::plugin, fx::plugin, world::plugin, player::plugin, interact::plugin, guests::plugin))
    .add_plugins((hud::plugin, menu::plugin, talk::plugin, sky::plugin, light::plugin, games::plugin, save::plugin))
    .add_plugins((controls::plugin, list::plugin, settings::plugin, sound::plugin, title::plugin, story::plugin, notebook::plugin, chart::plugin, decorate::plugin, skills::plugin, belts::plugin, tools::plugin, touch::plugin, prompt::plugin))
    .add_plugins((matter::plugin, bag::plugin, stream::plugin, weather::plugin, discoveries::plugin, quiet::plugin, home::plugin, bedtime::plugin, wardrobe::plugin, mirror::plugin, together::plugin, typing::plugin))
    .add_systems(Update, (come_true.run_if(governs), rejoice, fulfil.run_if(in_state(Mode::World))).chain());
    #[cfg(feature = "dev")]
    app.add_plugins(demo::plugin);
    app.run();
}

/// Asks for no more than flat pictures need. With ray tracing on offer some drivers load a lot more.
fn graphics() -> RenderPlugin {
    let settings = WgpuSettings { disabled_features: Some(WgpuFeatures::all_experimental_mask()), memory_hints: MemoryHints::MemoryUsage, ..default() };
    RenderPlugin { render_creation: settings.into(), ..default() }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Eye,
        Camera2d,
        Msaa::Off,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: VIEW.x, min_height: VIEW.y },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// Loading leaves about 100 MB behind that glibc would keep for later.
fn tidy_up() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: malloc_trim only returns free pages and may be called from any thread.
    unsafe {
        libc::malloc_trim(0);
    }
}

/// Real seconds that a game hour lasts.
pub const HOUR_SECONDS: f32 = 42.0;

fn pass_time(time: Res<Time>, mode: Res<State<Mode>>, party: Res<Party>, mut play: ResMut<Play>) {
    let hours = time.delta_secs() / HOUR_SECONDS / (1.0 + play.stat(Stat::Slow));
    let game = play.bypass_change_detection();
    if party.is_visiting() { game.live(hours) } else { game.pass(hours) }
    // Menus only need to know when something else happens than time.
    if **mode == Mode::World {
        play.set_changed();
    }
}

/// Wishes that came true and have not been told yet.
#[derive(Resource, Default)]
struct Dreams(Vec<Wish>);

/// Ticks off Alma's list.
fn come_true(mut play: ResMut<Play>, mut party: ResMut<Party>, mut dreams: ResMut<Dreams>) {
    if !Wish::ALL.into_iter().any(|w| !play.granted.contains(&w) && play.progress(w) >= w.goal()) {
        return;
    }
    if let Some(wish) = play.grant() {
        dreams.0.push(wish);
        party.tell(Happening::Wish(wish));
    }
}

fn rejoice(mut happened: MessageReader<Happened>, mut dreams: ResMut<Dreams>) {
    dreams.0.extend(happened.read().filter_map(|Happened(_, what)| if let Happening::Wish(wish) = what { Some(*wish) } else { None }));
}

fn fulfil(mut commands: Commands, mut play: ResMut<Play>, mut dreams: ResMut<Dreams>, mut next: ResMut<NextState<Mode>>, mut sounds: sound::Sounds) {
    let Some(wish) = dreams.0.pop() else { return };
    play.rejoice();
    sounds.play("wish");
    commands.insert_resource(Talk {
        face: Face::Thing("wish".into()),
        name: wish.name().into(),
        role: tr!("wish-count", count = play.granted.len(), goal = Wish::ALL.len()),
        hearts: None,
        page: None,
        text: tr!("wish-granted", words = wish.granted()),
    });
    next.set(Mode::Talk);
}
