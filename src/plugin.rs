//! Bevy window and board UI (v0.2).

use crate::input::{
    key_down_is_actionable, map_key, overlay_message, overlay_visible, GameInput, InputKey,
    Modifiers,
};
use crate::logic::{Direction, Game};
use crate::rng::GameRng;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::MouseButtonInput;
use bevy::input::ButtonInput;
use bevy::input::ButtonState;
use bevy::picking::hover::Hovered;
use bevy::picking::input::mouse_pick_events;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui_widgets::{observe, Activate, Button};
use bevy::window::{CursorMoved, Window, WindowEvent};
use bevy::winit::EventLoopProxyWrapper;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayState>()
            .add_systems(Startup, (setup_window_title, setup_ui))
            .add_systems(
                First,
                forward_os_mouse_to_window_events.before(mouse_pick_events),
            )
            .add_systems(Update, (keyboard_controls, sync_view));
    }
}

/// Winit publishes typed messages before `WindowEvent` on each update; without this,
/// `PointerInputPlugin` never sees mouse presses in headless runs (no `WinitPlugin`).
fn forward_os_mouse_to_window_events(
    winit: Option<Res<EventLoopProxyWrapper>>,
    mut cursor_moved: MessageReader<CursorMoved>,
    mut mouse_buttons: MessageReader<MouseButtonInput>,
    mut window_events: MessageWriter<WindowEvent>,
) {
    if winit.is_some() {
        return;
    }
    for event in cursor_moved.read() {
        window_events.write(WindowEvent::CursorMoved(event.clone()));
    }
    for event in mouse_buttons.read() {
        window_events.write(WindowEvent::MouseButtonInput(*event));
    }
}

#[derive(Resource)]
struct PlayState {
    game: Game,
    rng: GameRng,
    best: u32,
}

impl Default for PlayState {
    fn default() -> Self {
        let mut rng = GameRng::new();
        Self {
            game: Game::new_game(&mut rng),
            rng,
            best: 0,
        }
    }
}

#[derive(Component)]
struct TileCell(usize);

#[derive(Component)]
struct ScoreText;

#[derive(Component)]
struct BestText;

#[derive(Component)]
struct OverlayPanel;

#[derive(Component)]
struct OverlayMessage;

#[derive(Component)]
struct WinButtons;

#[derive(Component)]
struct LossButtons;

fn setup_window_title(mut windows: Query<&mut Window>) {
    for mut window in &mut windows {
        window.title = "2048".to_string();
    }
}

fn srgb(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
    Color::srgb_u8(r, g, b)
}

fn tile_colors(value: u32) -> (Color, Color) {
    let (bg, fg) = match value {
        0 => ("#cdc1b4", "#776e65"),
        2 => ("#eee4da", "#776e65"),
        4 => ("#ede0c8", "#776e65"),
        8 => ("#f2b179", "#f9f6f2"),
        16 => ("#f59563", "#f9f6f2"),
        32 => ("#f67c5f", "#f9f6f2"),
        64 => ("#f65e3b", "#f9f6f2"),
        128 => ("#edcf72", "#f9f6f2"),
        256 => ("#edcc61", "#f9f6f2"),
        512 => ("#edc850", "#f9f6f2"),
        1024 => ("#edc53f", "#f9f6f2"),
        2048 => ("#edc22e", "#f9f6f2"),
        _ => ("#3c3a32", "#f9f6f2"),
    };
    (srgb(bg), srgb(fg))
}

fn text_bundle(label: &str, size: f32) -> impl Bundle {
    (
        Text::new(label),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(srgb("#776e65")),
    )
}

fn styled_button(label: &str) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        Node {
            padding: UiRect::axes(px(20.0), px(10.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(3.0)),
            ..default()
        },
        BackgroundColor(srgb("#8f7a66")),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(srgb("#f9f6f2")),
            Pickable::IGNORE,
        )],
    )
}

fn setup_ui(mut commands: Commands) {
    commands.spawn(Camera2d);

    let board = spawn_board_area(&mut commands);
    let page_bg = srgb("#faf8ef");
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(px(24.0)),
                row_gap: px(16.0),
                ..default()
            },
            BackgroundColor(page_bg),
            children![
                (
                    Node {
                        width: px(500.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::FlexStart,
                        ..default()
                    },
                    children![
                        text_bundle("2048", 48.0),
                        (
                            Node {
                                column_gap: px(8.0),
                                ..default()
                            },
                            children![score_well("SCORE", ScoreText), score_well("BEST", BestText),]
                        ),
                    ]
                ),
                (
                    Node {
                        width: px(500.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        text_bundle("Join the numbers and get to the 2048 tile!", 18.0,),
                        (styled_button("New Game"), observe(new_game_activate),),
                    ]
                ),
            ],
        ))
        .add_child(board);
}

fn spawn_board_area(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            Node {
                width: px(500.0),
                height: px(500.0),
                position_type: PositionType::Relative,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: percent(100),
                        height: percent(100),
                        flex_wrap: FlexWrap::Wrap,
                        padding: UiRect::all(px(15.0)),
                        column_gap: px(15.0),
                        row_gap: px(15.0),
                        border_radius: BorderRadius::all(px(6.0)),
                        ..default()
                    },
                    BackgroundColor(srgb("#bbada0")),
                ))
                .with_children(|board| {
                    for i in 0..16 {
                        let (bg, fg) = tile_colors(0);
                        board.spawn((
                            Node {
                                width: px(106.0),
                                height: px(106.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(px(3.0)),
                                ..default()
                            },
                            BackgroundColor(bg),
                            TileCell(i),
                            children![(
                                Text::new(""),
                                TextFont {
                                    font_size: FontSize::Px(35.0),
                                    ..default()
                                },
                                TextColor(fg),
                            )],
                        ));
                    }
                });

            parent.spawn((
                Node {
                    width: percent(100),
                    height: percent(100),
                    position_type: PositionType::Absolute,
                    top: px(0.0),
                    left: px(0.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::srgba(
                    238.0 / 255.0,
                    228.0 / 255.0,
                    218.0 / 255.0,
                    0.73,
                )),
                OverlayPanel,
                children![(
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(16.0),
                        ..default()
                    },
                    children![
                        (
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(48.0),
                                ..default()
                            },
                            TextColor(srgb("#776e65")),
                            OverlayMessage,
                        ),
                        (
                            Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: px(12.0),
                                display: Display::None,
                                ..default()
                            },
                            WinButtons,
                            children![
                                (styled_button("Keep going"), observe(keep_going_activate),),
                                (styled_button("Try again"), observe(try_again_activate),),
                            ]
                        ),
                        (
                            Node {
                                display: Display::None,
                                ..default()
                            },
                            LossButtons,
                            children![(styled_button("Try again"), observe(try_again_activate),)],
                        ),
                    ]
                )],
            ));
        })
        .id()
}

fn score_well(label: &str, marker: impl Component) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(25.0), px(15.0)),
            border_radius: BorderRadius::all(px(3.0)),
            ..default()
        },
        BackgroundColor(srgb("#bbada0")),
        children![
            (
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(srgb("#eee4da")),
            ),
            (
                Text::new("0"),
                TextFont {
                    font_size: FontSize::Px(25.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                marker,
            ),
        ],
    )
}

fn new_game_activate(_: On<Activate>, mut state: ResMut<PlayState>) {
    restart_game(&mut state);
}

fn keep_going_activate(_: On<Activate>, mut state: ResMut<PlayState>) {
    state.game.keep_going();
}

fn try_again_activate(_: On<Activate>, mut state: ResMut<PlayState>) {
    restart_game(&mut state);
}

fn restart_game(state: &mut PlayState) {
    state.game = Game::new_game(&mut state.rng);
}

fn keyboard_modifiers(keys: &ButtonInput<Key>) -> Modifiers {
    Modifiers {
        ctrl: keys.pressed(Key::Control),
        alt: keys.pressed(Key::Alt),
        shift: keys.pressed(Key::Shift),
        super_key: keys.pressed(Key::Super),
    }
}

fn bevy_input_key(key: &Key) -> Option<InputKey> {
    match key {
        Key::Character(s) => s.chars().next().map(InputKey::Character),
        Key::ArrowUp => Some(InputKey::ArrowUp),
        Key::ArrowDown => Some(InputKey::ArrowDown),
        Key::ArrowLeft => Some(InputKey::ArrowLeft),
        Key::ArrowRight => Some(InputKey::ArrowRight),
        _ => None,
    }
}

fn keyboard_controls(
    mut reader: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<Key>>,
    mut state: ResMut<PlayState>,
) {
    let modifiers = keyboard_modifiers(&keys);
    for event in reader.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        if !key_down_is_actionable(event.repeat) {
            continue;
        }
        let Some(input_key) = bevy_input_key(&event.logical_key) else {
            continue;
        };
        let Some(action) = map_key(modifiers, input_key) else {
            continue;
        };
        match action {
            GameInput::Restart => restart_game(&mut state),
            GameInput::Move(dir) => {
                apply_move(&mut state, dir);
            }
        }
    }
}

fn apply_move(state: &mut PlayState, dir: Direction) {
    if state.game.move_dir(dir, &mut state.rng) && state.game.score > state.best {
        state.best = state.game.score;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_view(
    state: Res<PlayState>,
    mut tiles: Query<(&TileCell, &mut BackgroundColor, &Children)>,
    mut tile_text: Query<
        (&mut Text, &mut TextColor),
        (
            Without<ScoreText>,
            Without<BestText>,
            Without<OverlayMessage>,
        ),
    >,
    mut score: Query<&mut Text, (With<ScoreText>, Without<BestText>, Without<OverlayMessage>)>,
    mut best: Query<&mut Text, (With<BestText>, Without<ScoreText>, Without<OverlayMessage>)>,
    mut overlay: Query<
        &mut Node,
        (
            With<OverlayPanel>,
            Without<WinButtons>,
            Without<LossButtons>,
        ),
    >,
    mut overlay_msg: Query<
        &mut Text,
        (With<OverlayMessage>, Without<ScoreText>, Without<BestText>),
    >,
    mut win_btns: Query<
        &mut Node,
        (
            With<WinButtons>,
            Without<LossButtons>,
            Without<OverlayPanel>,
        ),
    >,
    mut loss_btns: Query<
        &mut Node,
        (
            With<LossButtons>,
            Without<WinButtons>,
            Without<OverlayPanel>,
        ),
    >,
) {
    for (TileCell(i), mut bg, children) in &mut tiles {
        let x = i % 4;
        let y = i / 4;
        let v = state.game.get(x, y);
        let (color, fg) = tile_colors(v);
        *bg = BackgroundColor(if v == 0 { srgb("#cdc1b4") } else { color });
        if let Some(&child) = children.first() {
            if let Ok((mut label, mut text_color)) = tile_text.get_mut(child) {
                **label = if v == 0 { String::new() } else { v.to_string() };
                *text_color = TextColor(fg);
            }
        }
    }

    if let Ok(mut t) = score.single_mut() {
        **t = state.game.score.to_string();
    }
    if let Ok(mut t) = best.single_mut() {
        **t = state.best.to_string();
    }

    let show = overlay_visible(&state.game);
    if let Ok(mut node) = overlay.single_mut() {
        node.display = if show { Display::Flex } else { Display::None };
    }

    if let Ok(mut t) = overlay_msg.single_mut() {
        **t = overlay_message(&state.game).unwrap_or("").to_string();
    }

    let win = show && !state.game.over;
    let loss = show && state.game.over;
    if let Ok(mut n) = win_btns.single_mut() {
        n.display = if win { Display::Flex } else { Display::None };
    }
    if let Ok(mut n) = loss_btns.single_mut() {
        n.display = if loss { Display::Flex } else { Display::None };
    }
}

#[cfg(test)]
mod keyboard_control_tests {
    use super::*;
    use crate::rng::GameRng;
    use bevy::app::ScheduleRunnerPlugin;
    use bevy::input::keyboard::KeyCode;
    use bevy::input::InputPlugin;

    fn keyboard_app(state: PlayState) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()));
        app.add_plugins(InputPlugin);
        app.insert_resource(state);
        app.add_systems(Update, keyboard_controls);
        app
    }

    fn press_key(app: &mut App, logical_key: Key, key_code: KeyCode, repeat: bool) {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key,
            state: ButtonState::Pressed,
            text: None,
            repeat,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }

    #[test]
    fn keyboard_controls_handles_repeated_move_key() {
        let mut game = Game::new_empty();
        game.set(3, 0, 2);
        let mut app = keyboard_app(PlayState {
            game,
            rng: GameRng::new(),
            best: 0,
        });
        press_key(&mut app, Key::ArrowLeft, KeyCode::ArrowLeft, true);
        let state = app.world().resource::<PlayState>();
        assert_eq!(
            state.game.get(0, 0),
            2,
            "repeat left arrow should move the tile"
        );
    }

    #[test]
    fn keyboard_controls_handles_repeated_restart_key() {
        let mut game = Game::new_empty();
        game.set(0, 0, 512);
        game.score = 1000;
        let mut app = keyboard_app(PlayState {
            game,
            rng: GameRng::new(),
            best: 0,
        });
        press_key(&mut app, Key::Character("R".into()), KeyCode::KeyR, true);
        let state = app.world().resource::<PlayState>();
        assert_eq!(state.game.score, 0, "repeat R should restart");
        let tiles = (0..4)
            .flat_map(|y| (0..4).map(move |x| state.game.get(x, y)))
            .filter(|&v| v != 0)
            .count();
        assert_eq!(tiles, 2, "repeat R should start a fresh board");
    }
}

#[cfg(test)]
mod button_pointer_tests {
    use super::*;
    use crate::logic::Game;
    use bevy::app::ScheduleRunnerPlugin;
    use bevy::asset::AssetPlugin;
    use bevy::camera::RenderTarget;
    use bevy::ecs::hierarchy::ChildOf;
    use bevy::image::ImagePlugin;
    use bevy::input::InputPlugin;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerClick, PointerPress};
    use bevy::picking::pointer::{PointerButton, PointerId};
    use bevy::picking::prelude::DefaultPickingPlugins;
    use bevy::ui::Pressed;
    use bevy::ui_widgets::ButtonPlugin;
    use bevy::window::{PrimaryWindow, WindowPlugin, WindowRef};
    use core::time::Duration;

    fn board_fingerprint(game: &Game) -> [u32; 16] {
        std::array::from_fn(|i| game.get(i % 4, i / 4))
    }

    fn occupied_tiles(game: &Game) -> usize {
        board_fingerprint(game)
            .into_iter()
            .filter(|&v| v != 0)
            .count()
    }

    fn pointer_test_app(state: PlayState) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins.set(ScheduleRunnerPlugin::run_once()),
            WindowPlugin::default(),
            AssetPlugin::default(),
            ImagePlugin::default(),
            InputPlugin,
            ButtonPlugin,
            DefaultPickingPlugins,
        ));
        app.insert_resource(state);
        app
    }

    fn label_button_entity(world: &mut World, label: &str) -> Entity {
        for (text_entity, text) in world.query::<(Entity, &Text)>().iter(world) {
            if text.as_str() == label {
                let parent = world
                    .get::<ChildOf>(text_entity)
                    .expect("label should have parent")
                    .parent();
                assert!(world.get::<Button>(parent).is_some());
                return parent;
            }
        }
        panic!("button with label {label:?} not found");
    }

    fn text_child_is_not_pickable(world: &World, button: Entity) {
        let child = world
            .get::<Children>(button)
            .and_then(|c| c.first())
            .copied()
            .expect("button should have label child");
        assert_eq!(
            world.get::<Pickable>(child),
            Some(&Pickable::IGNORE),
            "label text must not steal pointer hits from the button"
        );
    }

    fn pointer_press_release(app: &mut App, button: Entity) {
        let (window, pointer, hit) = {
            let world = app.world_mut();
            let window = world
                .query_filtered::<Entity, With<PrimaryWindow>>()
                .single(world)
                .expect("primary window");
            let target = RenderTarget::Window(WindowRef::Entity(window))
                .normalize(Some(window))
                .expect("render target");
            let location = bevy::picking::pointer::Location {
                target,
                position: Vec2::new(100.0, 100.0),
            };
            let pointer = Pointer::new(PointerId::Mouse, location);
            let hit = HitData::new(window, 0.0, None, None);
            (window, pointer, hit)
        };
        let _ = window;
        app.world_mut().commands().trigger(PointerPress {
            entity: button,
            pointer: pointer.clone(),
            button: PointerButton::Primary,
            hit: hit.clone(),
            count: 1,
        });
        app.update();
        assert!(
            app.world().get::<Pressed>(button).is_some(),
            "press should mark the button pressed"
        );
        app.world_mut().commands().trigger(PointerClick {
            entity: button,
            pointer,
            button: PointerButton::Primary,
            hit,
            duration: Duration::from_millis(50),
            count: 1,
        });
        app.update();
    }

    fn spawn_labeled_button(
        commands: &mut Commands,
        label: &str,
        activate: fn(On<Activate>, ResMut<PlayState>),
    ) {
        commands.spawn((
            Node {
                width: px(120.0),
                height: px(40.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            children![(styled_button(label), observe(activate),)],
        ));
    }

    #[test]
    fn new_game_button_restarts_on_pointer_click() {
        let mut rng = GameRng::new();
        let before = Game::new_game(&mut rng);
        let fingerprint = board_fingerprint(&before);
        let mut app = pointer_test_app(PlayState {
            game: before,
            rng,
            best: 99,
        });
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_labeled_button(&mut commands, "New Game", new_game_activate);
        });
        app.update();
        let button = label_button_entity(app.world_mut(), "New Game");
        text_child_is_not_pickable(app.world(), button);
        pointer_press_release(&mut app, button);
        let state = app.world().resource::<PlayState>();
        assert_eq!(state.best, 99, "restart should keep best score");
        assert_eq!(
            occupied_tiles(&state.game),
            2,
            "restart should deal two tiles"
        );
        assert_ne!(
            board_fingerprint(&state.game),
            fingerprint,
            "pointer click must restart the board"
        );
    }

    #[test]
    fn try_again_button_restarts_on_pointer_click() {
        let mut rng = GameRng::new();
        let mut game = Game::new_game(&mut rng);
        game.over = true;
        let fingerprint = board_fingerprint(&game);
        let mut app = pointer_test_app(PlayState {
            game,
            rng,
            best: 42,
        });
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_labeled_button(&mut commands, "Try again", try_again_activate);
        });
        app.update();
        let button = label_button_entity(app.world_mut(), "Try again");
        text_child_is_not_pickable(app.world(), button);
        pointer_press_release(&mut app, button);
        let state = app.world().resource::<PlayState>();
        assert_eq!(state.best, 42, "restart should keep best score");
        assert!(!state.game.over, "try again should clear game-over");
        assert_eq!(
            occupied_tiles(&state.game),
            2,
            "restart should deal two tiles"
        );
        assert_ne!(
            board_fingerprint(&state.game),
            fingerprint,
            "pointer click must restart the board"
        );
    }
}

#[cfg(test)]
mod winit_mouse_button_tests {
    use super::*;
    use crate::logic::Game;
    use bevy::app::ScheduleRunnerPlugin;
    use bevy::ecs::hierarchy::ChildOf;
    use bevy::input::mouse::MouseButtonInput;
    use bevy::ui::{ComputedNode, UiGlobalTransform};
    use bevy::window::Window;
    use bevy::window::{PrimaryWindow, WindowPlugin, WindowResolution};
    use bevy::winit::converters::{convert_element_state, convert_mouse_button};
    use bevy::winit::WinitPlugin;
    use winit::event::{ElementState, MouseButton as WinitMouseButton};

    fn sentinel_play_state(over: bool) -> PlayState {
        let rng = GameRng::new();
        let mut game = Game::new_empty();
        game.set(0, 0, 2);
        game.set(1, 0, 4);
        game.set(2, 0, 8);
        game.score = 16;
        game.over = over;
        PlayState {
            game,
            rng,
            best: 50,
        }
    }

    fn headless_game_app(state: PlayState) -> App {
        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .build()
                .disable::<WinitPlugin>()
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        resolution: WindowResolution::new(800, 600),
                        ..default()
                    }),
                    ..default()
                }),
        );
        app.add_plugins(ScheduleRunnerPlugin::run_once());
        app.add_plugins(GamePlugin);
        app.insert_resource(state);
        app.finish();
        app.cleanup();
        app
    }

    fn settle_layout(app: &mut App) {
        for _ in 0..8 {
            app.update();
        }
    }

    fn primary_window(world: &mut World) -> Entity {
        world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .expect("primary window")
    }

    fn labeled_button_entity(world: &mut World, label: &str) -> Entity {
        for (text_entity, text) in world.query::<(Entity, &Text)>().iter(world) {
            if text.as_str() == label {
                let parent = world
                    .get::<ChildOf>(text_entity)
                    .expect("label child")
                    .parent();
                assert!(world.get::<Button>(parent).is_some());
                return parent;
            }
        }
        panic!("button {label:?} not found");
    }

    fn loss_try_again_button(world: &mut World) -> Entity {
        let loss_row = world
            .query_filtered::<Entity, With<LossButtons>>()
            .single(world)
            .expect("loss buttons");
        let children: Vec<Entity> = world
            .get::<Children>(loss_row)
            .expect("loss row children")
            .to_vec();
        for child in children {
            if world.get::<Button>(child).is_some() {
                return child;
            }
        }
        panic!("try again button under loss overlay missing");
    }

    fn click_position_on_button(world: &mut World, button: Entity) -> Vec2 {
        let node = world
            .get::<ComputedNode>(button)
            .expect("button should be laid out")
            .clone();
        let transform = *world
            .get::<UiGlobalTransform>(button)
            .expect("button should have global transform");
        let camera_scale = world
            .query::<&Camera>()
            .iter(world)
            .find_map(|camera| camera.target_scaling_factor())
            .unwrap_or(1.0);
        let (width, height, scale_factor) = {
            let window = world
                .query_filtered::<&Window, With<PrimaryWindow>>()
                .single(world)
                .expect("window");
            (
                window.physical_width().max(1),
                window.physical_height().max(1),
                window.resolution.scale_factor(),
            )
        };
        for y in (0..height).step_by(8) {
            for x in (0..width).step_by(8) {
                let logical = Vec2::new(x as f32, y as f32) / scale_factor;
                let pointer = logical * camera_scale;
                if node.contains_point(transform, pointer) {
                    return logical;
                }
            }
        }
        panic!("could not find a pointer position on the button");
    }

    fn inject_winit_cursor_moved(world: &mut World, window: Entity, position: Vec2) {
        world.write_message(CursorMoved {
            window,
            position,
            delta: Some(Vec2::ZERO),
        });
    }

    fn inject_winit_mouse_input(world: &mut World, window: Entity, state: ElementState) {
        let input = MouseButtonInput {
            button: convert_mouse_button(WinitMouseButton::Left),
            state: convert_element_state(state),
            window,
        };
        world.write_message(input);
    }

    fn winit_click_at(app: &mut App, position: Vec2) {
        let window = primary_window(app.world_mut());
        inject_winit_cursor_moved(app.world_mut(), window, position);
        app.update();
        inject_winit_mouse_input(app.world_mut(), window, ElementState::Pressed);
        app.update();
        inject_winit_mouse_input(app.world_mut(), window, ElementState::Released);
        app.update();
    }

    fn occupied_tiles(game: &Game) -> usize {
        (0..16).filter(|i| game.get(i % 4, i / 4) != 0).count()
    }

    fn assert_restarted(state: &PlayState, fingerprint: [u32; 16]) {
        assert_eq!(state.best, 50, "best score should stay");
        assert_eq!(state.game.score, 0, "score should reset");
        assert_eq!(occupied_tiles(&state.game), 2, "fresh board has two tiles");
        assert_ne!(
            std::array::from_fn(|i| state.game.get(i % 4, i / 4)),
            fingerprint,
            "board layout should change after restart"
        );
    }

    #[test]
    fn winit_mouse_button_restarts_new_game() {
        let before = sentinel_play_state(false);
        let fingerprint = std::array::from_fn(|i| before.game.get(i % 4, i / 4));
        let mut app = headless_game_app(before);
        settle_layout(&mut app);
        let button = labeled_button_entity(app.world_mut(), "New Game");
        let center = click_position_on_button(app.world_mut(), button);
        winit_click_at(&mut app, center);
        let state = app.world().resource::<PlayState>();
        assert_restarted(state, fingerprint);
    }

    #[test]
    fn winit_mouse_button_restarts_try_again() {
        let before = sentinel_play_state(true);
        let fingerprint = std::array::from_fn(|i| before.game.get(i % 4, i / 4));
        let mut app = headless_game_app(before);
        settle_layout(&mut app);
        let button = loss_try_again_button(app.world_mut());
        let center = click_position_on_button(app.world_mut(), button);
        winit_click_at(&mut app, center);
        let state = app.world().resource::<PlayState>();
        assert!(!state.game.over, "try again clears game over");
        assert_restarted(state, fingerprint);
    }
}
