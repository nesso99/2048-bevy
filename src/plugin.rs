//! Bevy window, board UI, and v0.3 tile motion.

use crate::hook::{HookAction, TestHook};
use crate::input::{
    key_down_is_actionable, map_key, overlay_message, overlay_visible, GameInput, InputKey,
    Modifiers,
};
use crate::logic::{Direction, Game, Sprite};
use crate::motion::{present, present_overlay, present_score, score_delta};
use crate::rng::GameRng;
use crate::save::{self, Loaded};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonInput;
use bevy::input::ButtonState;
use bevy::picking::hover::Hovered;
use bevy::picking::Pickable;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::text::{FontSize, FontWeight};
use bevy::ui_widgets::{observe, Activate, Button};
use bevy::window::Window;
use std::path::PathBuf;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayState>()
            .init_resource::<MotionClock>()
            .add_systems(Startup, (setup_window_title, setup_ui))
            .add_systems(
                Update,
                (
                    keyboard_controls,
                    tick_motion,
                    sync_motion,
                    animate_motion,
                    fade_overlay,
                    sync_view,
                )
                    .chain(),
            );
        if let Some(hook) = TestHook::from_env() {
            app.insert_resource(hook)
                .add_systems(Update, test_hook.before(keyboard_controls));
        }
    }
}

#[derive(Resource)]
struct PlayState {
    game: Game,
    rng: GameRng,
    best: u32,
    /// Score the view last drew. Starts at 0 so the first positive score shows +N.
    seen_score: u32,
    epoch: u64,
    /// None when this session stays in memory (unreadable save, or a test).
    save_path: Option<PathBuf>,
}

impl PlayState {
    fn open(game: Game, rng: GameRng, best: u32, save_path: Option<PathBuf>) -> Self {
        Self {
            game,
            rng,
            best,
            seen_score: 0,
            epoch: 1,
            save_path,
        }
    }

    #[cfg(test)]
    fn ready(game: Game, rng: GameRng, best: u32) -> Self {
        Self::open(game, rng, best, None)
    }

    fn boot(path: PathBuf) -> Self {
        let mut rng = GameRng::new();
        match save::load(&path) {
            Loaded::Game { game, best } => {
                let best = best.max(game.score);
                let state = Self::open(game, rng, best, Some(path));
                persist(&state);
                state
            }
            Loaded::Fresh { best } => {
                let game = Game::new_game(&mut rng);
                let state = Self::open(game, rng, best, Some(path));
                persist(&state);
                state
            }
            Loaded::Memory { best } => {
                let game = Game::new_game(&mut rng);
                Self::open(game, rng, best, None)
            }
        }
    }
}

impl Default for PlayState {
    fn default() -> Self {
        Self::boot(save::save_path())
    }
}

#[derive(Resource, Default)]
struct MotionClock {
    applied_epoch: u64,
    tile_ms: f32,
    overlay_ms: f32,
    overlay_on: bool,
}

#[derive(Component)]
struct TileLayer;

#[derive(Component, Clone, Copy)]
struct TileSprite(Sprite);

#[derive(Component)]
struct TileLabel;

#[derive(Component)]
struct ScoreWell;

#[derive(Component)]
struct BestWell;

#[derive(Component)]
struct ScoreAddition;

/// `true` on overlay chrome that fades with the veil. New Game stays `false`.
#[derive(Component)]
struct FadeSlot(bool);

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

fn styled_button(label: &str, fades: bool) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        FadeSlot(fades),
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
            FadeSlot(fades),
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
                            children![
                                (score_well("SCORE", ScoreText), ScoreWell),
                                (score_well("BEST", BestText), BestWell),
                            ]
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
                        (styled_button("New Game", false), observe(new_game_activate),),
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
                    for _ in 0..16 {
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
                    ..default()
                },
                TileLayer,
            ));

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
                                (
                                    styled_button("Keep going", true),
                                    observe(keep_going_activate),
                                ),
                                (
                                    styled_button("Try again", true),
                                    observe(try_again_activate),
                                ),
                            ]
                        ),
                        (
                            Node {
                                display: Display::None,
                                ..default()
                            },
                            LossButtons,
                            children![(
                                styled_button("Try again", true),
                                observe(try_again_activate),
                            )],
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
    keep_going(&mut state);
}

fn try_again_activate(_: On<Activate>, mut state: ResMut<PlayState>) {
    restart_game(&mut state);
}

fn keep_going(state: &mut PlayState) {
    state.game.keep_going();
}

fn restart_game(state: &mut PlayState) {
    state.game = Game::new_game(&mut state.rng);
    state.epoch = state.epoch.wrapping_add(1);
    persist(state);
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

fn test_hook(mut hook: ResMut<TestHook>, mut state: ResMut<PlayState>, mut commands: Commands) {
    for action in hook.poll() {
        match action {
            HookAction::Move(dir) => {
                apply_move(&mut state, dir);
                hook.write_state(&state.game, state.best);
            }
            HookAction::NewGame => {
                restart_game(&mut state);
                hook.write_state(&state.game, state.best);
            }
            HookAction::Dump => hook.write_state(&state.game, state.best),
            HookAction::Frame => {
                if let Ok(path) = hook.prepare_frame() {
                    commands
                        .spawn(Screenshot::primary_window())
                        .observe(save_to_disk(path));
                }
            }
        }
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
    if state.game.move_dir(dir, &mut state.rng) {
        state.epoch = state.epoch.wrapping_add(1);
        if state.game.score > state.best {
            state.best = state.game.score;
        }
        persist(state);
    }
}

fn persist(state: &PlayState) {
    let Some(path) = &state.save_path else {
        return;
    };
    let game = if state.game.over {
        None
    } else {
        Some(&state.game)
    };
    // I/O failure keeps best and the board in memory for this session (wider than the original, which stops).
    let _ = save::write(path, state.best, game);
}

fn tick_motion(time: Res<Time>, state: Res<PlayState>, mut clock: ResMut<MotionClock>) {
    let dt = time.delta_secs() * 1000.0;
    if clock.applied_epoch == state.epoch {
        clock.tile_ms += dt;
    }
    let show = overlay_visible(&state.game);
    if show {
        if !clock.overlay_on {
            clock.overlay_ms = 0.0;
            clock.overlay_on = true;
        }
        clock.overlay_ms += dt;
    } else {
        clock.overlay_on = false;
        clock.overlay_ms = 0.0;
    }
}

fn sync_motion(
    mut commands: Commands,
    mut state: ResMut<PlayState>,
    mut clock: ResMut<MotionClock>,
    layer: Query<Entity, With<TileLayer>>,
    tiles: Query<Entity, With<TileSprite>>,
    pops: Query<Entity, With<ScoreAddition>>,
    score_well: Query<Entity, With<ScoreWell>>,
) {
    if clock.applied_epoch == state.epoch {
        return;
    }
    for entity in tiles.iter() {
        commands.entity(entity).despawn();
    }
    for entity in pops.iter() {
        commands.entity(entity).despawn();
    }
    let sprites = state.game.sprites().to_vec();
    if let Ok(layer) = layer.single() {
        commands.entity(layer).with_children(|parent| {
            for (z, sprite) in sprites.into_iter().enumerate() {
                parent.spawn(tile_bundle(sprite, z as i32));
            }
        });
    }
    let delta = score_delta(state.seen_score, state.game.score);
    state.seen_score = state.game.score;
    if let Some(delta) = delta {
        if let Ok(well) = score_well.single() {
            commands.entity(well).with_children(|parent| {
                parent.spawn(score_addition(delta));
            });
        }
    }
    clock.applied_epoch = state.epoch;
    clock.tile_ms = 0.0;
}

fn tile_bundle(sprite: Sprite, z: i32) -> impl Bundle {
    let frame = present(sprite, 0.0);
    let value = match sprite {
        Sprite::Slide { value, .. } | Sprite::Appear { value, .. } | Sprite::Pop { value, .. } => {
            value
        }
    };
    let (bg, fg) = tile_colors(value);
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(frame.left),
            top: px(frame.top),
            width: px(106.0),
            height: px(106.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(3.0)),
            ..default()
        },
        BackgroundColor(bg.with_alpha(frame.alpha)),
        UiTransform::from_scale(Vec2::splat(frame.scale)),
        ZIndex(z),
        TileSprite(sprite),
        children![(
            Text::new(value.to_string()),
            TextFont {
                font_size: FontSize::Px(35.0),
                ..default()
            },
            TextColor(fg.with_alpha(frame.alpha)),
            TileLabel,
        )],
    )
}

fn score_addition(delta: u32) -> impl Bundle {
    let fly = present_score(0.0);
    (
        Node {
            position_type: PositionType::Absolute,
            right: px(30.0),
            top: px(fly.top),
            ..default()
        },
        Text::new(format!("+{delta}")),
        TextFont {
            font_size: FontSize::Px(25.0),
            weight: FontWeight::BOLD,
            ..default()
        },
        TextColor(score_add_color(fly.alpha)),
        ScoreAddition,
    )
}

fn score_add_color(fade: f32) -> Color {
    Color::srgba(119.0 / 255.0, 110.0 / 255.0, 101.0 / 255.0, 0.9 * fade)
}

#[allow(clippy::type_complexity)]
fn animate_motion(
    clock: Res<MotionClock>,
    mut tiles: Query<(
        &TileSprite,
        &mut Node,
        &mut UiTransform,
        &mut BackgroundColor,
        &Children,
    )>,
    mut labels: Query<&mut TextColor, With<TileLabel>>,
    mut score: Query<
        (&mut Node, &mut TextColor),
        (With<ScoreAddition>, Without<TileSprite>, Without<TileLabel>),
    >,
) {
    for (TileSprite(sprite), mut node, mut transform, mut bg, children) in &mut tiles {
        let frame = present(*sprite, clock.tile_ms);
        node.left = px(frame.left);
        node.top = px(frame.top);
        transform.scale = Vec2::splat(frame.scale);
        let value = match *sprite {
            Sprite::Slide { value, .. }
            | Sprite::Appear { value, .. }
            | Sprite::Pop { value, .. } => value,
        };
        let (color, fg) = tile_colors(value);
        *bg = BackgroundColor(color.with_alpha(frame.alpha));
        if let Some(&child) = children.first() {
            if let Ok(mut text_color) = labels.get_mut(child) {
                *text_color = TextColor(fg.with_alpha(frame.alpha));
            }
        }
    }
    let fly = present_score(clock.tile_ms);
    for (mut node, mut color) in &mut score {
        node.top = px(fly.top);
        *color = TextColor(score_add_color(fly.alpha));
    }
}

#[allow(clippy::type_complexity)]
fn fade_overlay(
    state: Res<PlayState>,
    clock: Res<MotionClock>,
    mut panel: Query<&mut BackgroundColor, (With<OverlayPanel>, Without<FadeSlot>)>,
    mut message: Query<
        &mut TextColor,
        (With<OverlayMessage>, Without<FadeSlot>, Without<TileLabel>),
    >,
    mut chrome_bg: Query<
        (&FadeSlot, &mut BackgroundColor),
        (With<FadeSlot>, Without<OverlayPanel>),
    >,
    mut chrome_text: Query<
        (&FadeSlot, &mut TextColor),
        (With<FadeSlot>, Without<OverlayMessage>, Without<TileLabel>),
    >,
) {
    let fade = if overlay_visible(&state.game) {
        present_overlay(clock.overlay_ms)
    } else {
        0.0
    };
    if let Ok(mut bg) = panel.single_mut() {
        *bg = BackgroundColor(Color::srgba(
            238.0 / 255.0,
            228.0 / 255.0,
            218.0 / 255.0,
            0.73 * fade,
        ));
    }
    if let Ok(mut text) = message.single_mut() {
        *text = TextColor(srgb("#776e65").with_alpha(fade));
    }
    let button_bg = srgb("#8f7a66").with_alpha(fade);
    for (slot, mut bg) in &mut chrome_bg {
        if slot.0 {
            *bg = BackgroundColor(button_bg);
        }
    }
    let button_fg = srgb("#f9f6f2").with_alpha(fade);
    for (slot, mut text) in &mut chrome_text {
        if slot.0 {
            *text = TextColor(button_fg);
        }
    }
}

#[allow(clippy::type_complexity)]
fn sync_view(
    state: Res<PlayState>,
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
        let mut app = keyboard_app(PlayState::ready(game, GameRng::new(), 0));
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
        let mut app = keyboard_app(PlayState::ready(game, GameRng::new(), 0));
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
            children![(styled_button(label, false), observe(activate),)],
        ));
    }

    #[test]
    fn new_game_button_restarts_on_pointer_click() {
        let rng = GameRng::new();
        let mut game = Game::new_empty();
        game.set(0, 0, 2);
        game.set(1, 0, 4);
        game.set(2, 0, 8);
        game.score = 100;
        let mut app = pointer_test_app(PlayState::ready(game, rng, 99));
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_labeled_button(&mut commands, "New Game", new_game_activate);
        });
        app.update();
        let button = label_button_entity(app.world_mut(), "New Game");
        text_child_is_not_pickable(app.world(), button);
        pointer_press_release(&mut app, button);
        let state = app.world().resource::<PlayState>();
        assert_eq!(state.best, 99, "restart should keep best score");
        assert_eq!(state.game.score, 0, "restart should reset score");
        assert_eq!(
            occupied_tiles(&state.game),
            2,
            "restart should deal two tiles"
        );
    }

    #[test]
    fn try_again_button_restarts_on_pointer_click() {
        let rng = GameRng::new();
        let mut game = Game::new_empty();
        game.set(0, 0, 2);
        game.set(1, 0, 4);
        game.set(2, 0, 8);
        game.score = 50;
        game.over = true;
        let mut app = pointer_test_app(PlayState::ready(game, rng, 42));
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_labeled_button(&mut commands, "Try again", try_again_activate);
        });
        app.update();
        let button = label_button_entity(app.world_mut(), "Try again");
        text_child_is_not_pickable(app.world(), button);
        pointer_press_release(&mut app, button);
        let state = app.world().resource::<PlayState>();
        assert_eq!(state.best, 42, "restart should keep best score");
        assert_eq!(state.game.score, 0, "restart should reset score");
        assert!(!state.game.over, "try again should clear game-over");
        assert_eq!(
            occupied_tiles(&state.game),
            2,
            "restart should deal two tiles"
        );
    }
}

#[cfg(test)]
mod motion_view_tests {
    use super::*;
    use crate::logic::{Pos, SpawnRandom};
    use crate::motion::cell_px;
    use bevy::app::ScheduleRunnerPlugin;
    use bevy::ecs::hierarchy::ChildOf;
    use bevy::text::FontWeight;

    struct FixedRng;

    impl SpawnRandom for FixedRng {
        fn roll_unit(&mut self) -> f64 {
            0.0
        }

        fn pick_empty_index(&mut self, _: usize) -> usize {
            0
        }
    }

    fn px_of(val: Val) -> f32 {
        match val {
            Val::Px(n) => n,
            other => panic!("expected px, got {other:?}"),
        }
    }

    fn motion_app(state: PlayState) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()));
        app.insert_resource(state);
        app.init_resource::<MotionClock>();
        app.add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Node::default(), TileLayer));
            commands.spawn((Node::default(), ScoreWell));
            commands.spawn((Node::default(), BestWell));
        });
        app.add_systems(Update, (sync_motion, animate_motion).chain());
        app
    }

    fn moved_left() -> Game {
        let mut game = Game::new_empty();
        game.set(3, 0, 2);
        let mut rng = FixedRng;
        assert!(game.move_dir(Direction::Left, &mut rng));
        game
    }

    fn sprites_by_z(world: &mut World) -> Vec<(i32, Sprite, f32, f32, f32)> {
        let mut rows = Vec::new();
        let mut query = world.query::<(&TileSprite, &ZIndex, &Node, &UiTransform)>();
        for (TileSprite(sprite), z, node, transform) in query.iter(world) {
            rows.push((
                z.0,
                *sprite,
                px_of(node.left),
                px_of(node.top),
                transform.scale.x,
            ));
        }
        rows.sort_by_key(|row| row.0);
        rows
    }

    #[test]
    fn view_paints_in_order_and_slides_from_the_logical_cell() {
        let game = moved_left();
        let expected = game.sprites().to_vec();
        let mut app = motion_app(PlayState::ready(game, GameRng::new(), 0));
        app.update();
        let rows = sprites_by_z(app.world_mut());
        assert_eq!(rows.len(), expected.len());
        for (i, (z, sprite, left, _, scale)) in rows.iter().enumerate() {
            assert_eq!(*z, i as i32);
            assert_eq!(*sprite, expected[i]);
            let frame = present(*sprite, 0.0);
            assert!((left - frame.left).abs() < 1e-3);
            assert!((scale - frame.scale).abs() < 1e-3);
        }
        assert!(matches!(
            rows[0].1,
            Sprite::Slide {
                from: Pos { x: 3, y: 0 },
                to: Pos { x: 0, y: 0 },
                ..
            }
        ));
        assert!((rows[0].2 - cell_px(3.0)).abs() < 1e-3);

        app.world_mut().resource_mut::<MotionClock>().tile_ms = 50.0;
        app.update();
        let mid = sprites_by_z(app.world_mut());
        let mid_left = mid[0].2;
        assert!((mid_left - cell_px(1.5)).abs() < 1.0);
        assert!((mid_left - cell_px(0.0)).abs() > 1.0);

        {
            let mut state = app.world_mut().resource_mut::<PlayState>();
            apply_move(&mut state, Direction::Right);
        }
        app.update();
        assert_eq!(app.world().resource::<MotionClock>().tile_ms, 0.0);
        let again = sprites_by_z(app.world_mut());
        assert!(!again.is_empty());
        for (_, sprite, left, _, _) in &again {
            let frame = present(*sprite, 0.0);
            assert!(
                (left - frame.left).abs() < 1e-3,
                "slide restarts at the logical cell"
            );
            if let Sprite::Slide { from, .. } = sprite {
                assert!((left - cell_px(from.x as f32)).abs() < 1e-3);
            }
            assert!((left - mid_left).abs() > 1.0);
        }
        assert!(again.iter().any(|(_, sprite, _, _, _)| matches!(
            sprite,
            Sprite::Slide {
                value: 2,
                from: Pos { x: 0, y: 0 },
                ..
            }
        )));
    }

    #[test]
    fn score_addition_is_only_on_the_score_well() {
        let mut game = Game::new_empty();
        game.score = 8;
        let mut app = motion_app(PlayState::ready(game, GameRng::new(), 0));
        app.update();
        let world = app.world_mut();
        let mut additions = world.query::<(Entity, &Text, &TextFont, &Node, &TextColor)>();
        let found: Vec<_> = additions
            .iter(world)
            .filter(|(_, text, _, _, _)| text.as_str().starts_with('+'))
            .map(|(entity, text, font, node, color)| {
                (
                    entity,
                    text.as_str().to_string(),
                    font.font_size,
                    font.weight,
                    px_of(node.right),
                    px_of(node.top),
                    color.0.alpha(),
                )
            })
            .collect();
        assert_eq!(found.len(), 1);
        let (entity, label, size, weight, right, top, alpha) = &found[0];
        assert_eq!(label, "+8");
        assert_eq!(*size, FontSize::Px(25.0));
        assert_eq!(*weight, FontWeight::BOLD);
        assert!((right - 30.0).abs() < 1e-3);
        assert!((top - 25.0).abs() < 1e-3);
        assert!((alpha - 0.9).abs() < 1e-3);
        let parent = world.get::<ChildOf>(*entity).unwrap().parent();
        assert!(world.get::<ScoreWell>(parent).is_some());
        assert!(world.get::<BestWell>(parent).is_none());

        app.world_mut().resource_mut::<MotionClock>().tile_ms = 600.0;
        app.update();
        let mut tops = app
            .world_mut()
            .query::<(&Node, &TextColor, &ScoreAddition)>();
        let (node, color, _) = tops.single(app.world()).unwrap();
        assert!((px_of(node.top) - (-50.0)).abs() < 1e-2);
        assert!(color.0.alpha() < 1e-3);

        {
            let mut state = app.world_mut().resource_mut::<PlayState>();
            state.game.score = 12;
            state.epoch += 1;
        }
        app.update();
        let world = app.world_mut();
        let mut texts = world.query::<&Text>();
        let labels: Vec<_> = texts
            .iter(world)
            .map(|text| text.as_str().to_string())
            .filter(|text| text.starts_with('+'))
            .collect();
        assert_eq!(labels, vec!["+4".to_string()]);
    }

    #[test]
    fn negative_or_zero_delta_shows_no_score_addition() {
        let mut game = Game::new_empty();
        game.score = 0;
        let mut state = PlayState::ready(game, GameRng::new(), 0);
        state.seen_score = 20;
        let mut app = motion_app(state);
        app.update();
        let mut pops = app.world_mut().query::<&ScoreAddition>();
        assert_eq!(pops.iter(app.world()).count(), 0);
        assert_eq!(app.world().resource::<PlayState>().seen_score, 0);
    }

    #[test]
    fn overlay_stays_hidden_then_fades_and_prefers_game_over() {
        let mut game = Game::new_empty();
        game.over = true;
        game.won = true;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()));
        app.insert_resource(PlayState::ready(game, GameRng::new(), 0));
        app.insert_resource(MotionClock {
            applied_epoch: 1,
            tile_ms: 0.0,
            overlay_ms: 0.0,
            overlay_on: true,
        });
        app.add_systems(Startup, |mut commands: Commands| {
            commands.spawn((
                Node {
                    display: Display::Flex,
                    ..default()
                },
                BackgroundColor(Color::WHITE),
                OverlayPanel,
            ));
            commands.spawn((Text::new(""), TextColor(Color::WHITE), OverlayMessage));
            commands.spawn((
                Node {
                    display: Display::None,
                    ..default()
                },
                WinButtons,
            ));
            commands.spawn((
                Node {
                    display: Display::None,
                    ..default()
                },
                LossButtons,
            ));
        });
        app.add_systems(Update, (fade_overlay, sync_view).chain());
        app.update();
        let message = app
            .world_mut()
            .query_filtered::<&Text, With<OverlayMessage>>()
            .single(app.world())
            .unwrap()
            .as_str()
            .to_string();
        assert_eq!(message, "Game over!");
        let panel_alpha = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<OverlayPanel>>()
            .single(app.world())
            .unwrap()
            .0
            .alpha();
        assert!(panel_alpha < 1e-3);

        app.world_mut().resource_mut::<MotionClock>().overlay_ms = 2000.0;
        app.update();
        let panel_alpha = app
            .world_mut()
            .query_filtered::<&BackgroundColor, With<OverlayPanel>>()
            .single(app.world())
            .unwrap()
            .0
            .alpha();
        assert!((panel_alpha - 0.73).abs() < 1e-3);
        let display = app
            .world_mut()
            .query_filtered::<&Node, With<LossButtons>>()
            .single(app.world())
            .unwrap()
            .display;
        let win_display = app
            .world_mut()
            .query_filtered::<&Node, With<WinButtons>>()
            .single(app.world())
            .unwrap()
            .display;
        assert_eq!(display, Display::Flex);
        assert_eq!(win_display, Display::None);
    }
}

#[cfg(test)]
mod save_file_tests {
    use super::*;
    use bevy::app::ScheduleRunnerPlugin;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Tmp(PathBuf);

    impl Tmp {
        fn new(name: &str) -> Self {
            static N: AtomicU64 = AtomicU64::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let dir =
                std::env::temp_dir().join(format!("twenty48-{name}-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn path(&self) -> PathBuf {
            self.0.join("save.json")
        }

        fn dir(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    struct Unlock<'a>(&'a Path);

    impl Drop for Unlock<'_> {
        fn drop(&mut self) {
            let Ok(meta) = std::fs::metadata(self.0) else {
                return;
            };
            let mut perms = meta.permissions();
            perms.set_readonly(false);
            let _ = std::fs::set_permissions(self.0, perms);
        }
    }

    fn saved(path: &Path) -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn occupied(game: &Game) -> usize {
        game.cells().iter().filter(|&&v| v != 0).count()
    }

    fn origin(value: u32) -> [u32; 16] {
        let mut cells = [0; 16];
        cells[0] = value;
        cells
    }

    /// Right slide parks the hole in the corner beside 8 and 16, so a 2 or a 4 both lose.
    fn loss_board() -> [u32; 16] {
        [
            8, 16, 32, 0, 16, 32, 64, 128, 32, 64, 128, 256, 64, 128, 256, 512,
        ]
    }

    fn win_over_board() -> [u32; 16] {
        [
            512, 256, 512, 256, 1024, 1024, 4, 8, 16, 32, 64, 128, 2, 4, 8, 16,
        ]
    }

    fn view_app(state: PlayState) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()));
        app.insert_resource(state);
        app.init_resource::<MotionClock>();
        app.add_systems(Startup, |mut commands: Commands| {
            commands.spawn((Node::default(), TileLayer));
            commands.spawn((Node::default(), ScoreWell));
        });
        app.add_systems(Update, sync_motion);
        app
    }

    fn plus_labels(app: &mut App) -> Vec<String> {
        let world = app.world_mut();
        let mut query = world.query::<&Text>();
        query
            .iter(world)
            .map(|text| text.as_str().to_string())
            .filter(|text| text.starts_with('+'))
            .collect()
    }

    #[test]
    fn boot_writes_the_first_deal() {
        let tmp = Tmp::new("deal");
        let path = tmp.path();
        let state = PlayState::boot(path.clone());
        assert_eq!(occupied(&state.game), 2);
        assert_eq!(state.game.score, 0);
        assert_eq!(state.best, 0);
        let file = saved(&path);
        assert_eq!(file["bestScore"].as_u64(), Some(0));
        assert!(file["gameState"].is_object());
        assert_eq!(file["gameState"]["score"].as_u64(), Some(0));
        assert!(!file["gameState"]["grid"].as_array().unwrap().is_empty());
    }

    #[test]
    fn boot_writes_after_restore_and_tiles_appear() {
        let tmp = Tmp::new("restore");
        let path = tmp.path();
        let game = Game::from_save(origin(8), 40, false, false, false);
        save::write(&path, 10, Some(&game)).unwrap();
        let mut seeded = std::fs::read(&path).unwrap();
        seeded.push(b'\n');
        std::fs::write(&path, &seeded).unwrap();

        let state = PlayState::boot(path.clone());
        assert_eq!(state.game.cells(), origin(8));
        assert_eq!(state.game.score, 40);
        assert_eq!(state.best, 40, "boot stores score when it beats best");
        assert!(state
            .game
            .sprites()
            .iter()
            .all(|sprite| matches!(sprite, Sprite::Appear { .. })));
        let rewritten = std::fs::read(&path).unwrap();
        assert_ne!(rewritten, seeded);
        assert_eq!(saved(&path)["bestScore"].as_u64(), Some(40));
    }

    #[test]
    fn noop_move_does_not_write() {
        let tmp = Tmp::new("noop");
        let path = tmp.path();
        let game = Game::from_save(origin(2), 0, false, false, false);
        save::write(&path, 0, Some(&game)).unwrap();
        let mut state = PlayState::boot(path.clone());
        let parked = std::fs::read(&path).unwrap();
        apply_move(&mut state, Direction::Left);
        assert_eq!(state.game.cells(), origin(2));
        assert_eq!(std::fs::read(&path).unwrap(), parked);
    }

    #[test]
    fn changing_move_writes_score_and_best() {
        let tmp = Tmp::new("move");
        let path = tmp.path();
        let mut cells = [0u32; 16];
        cells[0] = 2;
        cells[1] = 2;
        let game = Game::from_save(cells, 0, false, false, false);
        save::write(&path, 0, Some(&game)).unwrap();
        let mut state = PlayState::boot(path.clone());
        apply_move(&mut state, Direction::Left);
        assert_eq!(state.game.get(0, 0), 4);
        assert_eq!(state.game.score, 4);
        assert_eq!(state.best, 4);
        let file = saved(&path);
        assert_eq!(file["bestScore"].as_u64(), Some(4));
        assert_eq!(file["gameState"]["score"].as_u64(), Some(4));
        assert_eq!(file["gameState"]["grid"][0].as_u64(), Some(4));
    }

    #[test]
    fn new_game_replaces_the_file_and_keeps_best() {
        let tmp = Tmp::new("new");
        let path = tmp.path();
        let mut cells = [0u32; 16];
        cells[0] = 512;
        cells[1] = 256;
        cells[5] = 128;
        let game = Game::from_save(cells, 80, false, false, false);
        save::write(&path, 90, Some(&game)).unwrap();
        let mut state = PlayState::boot(path.clone());
        restart_game(&mut state);
        assert_eq!(state.best, 90);
        assert_eq!(state.game.score, 0);
        assert_eq!(occupied(&state.game), 2);
        let bytes = std::fs::read(&path).unwrap();
        assert!(!bytes.is_empty());
        let file = saved(&path);
        assert_eq!(file["bestScore"].as_u64(), Some(90));
        assert!(file["gameState"].is_object());
        assert_eq!(file["gameState"]["score"].as_u64(), Some(0));
        let grid: Vec<u32> = file["gameState"]["grid"]
            .as_array()
            .unwrap()
            .iter()
            .map(|cell| cell.as_u64().unwrap() as u32)
            .collect();
        assert_eq!(grid, state.game.cells());
    }

    #[test]
    fn loss_deletes_the_game_and_keeps_best() {
        let tmp = Tmp::new("loss");
        let path = tmp.path();
        let game = Game::from_save(loss_board(), 30, false, false, false);
        save::write(&path, 100, Some(&game)).unwrap();
        let mut state = PlayState::boot(path.clone());
        apply_move(&mut state, Direction::Right);
        assert!(state.game.over);
        assert_eq!(state.game.score, 30);
        assert_eq!(state.best, 100);
        let file = saved(&path);
        assert!(file["gameState"].is_null());
        assert_eq!(file["bestScore"].as_u64(), Some(100));
        let again = PlayState::boot(path);
        assert!(!again.game.over);
        assert_eq!(occupied(&again.game), 2);
        assert_eq!(again.best, 100);
    }

    #[test]
    fn win_and_over_deletes_the_game() {
        let tmp = Tmp::new("winover");
        let path = tmp.path();
        let game = Game::from_save(win_over_board(), 0, false, false, false);
        save::write(&path, 0, Some(&game)).unwrap();
        let mut state = PlayState::boot(path.clone());
        apply_move(&mut state, Direction::Left);
        assert!(state.game.won);
        assert!(state.game.over);
        let file = saved(&path);
        assert!(file["gameState"].is_null());
        assert_eq!(file["bestScore"].as_u64(), Some(state.best as u64));
        let again = PlayState::boot(path);
        assert!(!again.game.won);
        assert!(!again.game.over);
        assert_eq!(occupied(&again.game), 2);
        assert_eq!(again.best, state.best);
    }

    #[test]
    fn keep_going_is_saved_only_by_the_next_changing_move() {
        let tmp = Tmp::new("keep");
        let path = tmp.path();
        let game = Game::from_save(origin(2048), 2048, false, true, false);
        save::write(&path, 2048, Some(&game)).unwrap();
        let mut state = PlayState::boot(path.clone());
        assert_eq!(overlay_message(&state.game), Some("You win!"));
        let parked = std::fs::read(&path).unwrap();

        apply_move(&mut state, Direction::Left);
        assert_eq!(std::fs::read(&path).unwrap(), parked);

        keep_going(&mut state);
        assert!(!overlay_visible(&state.game));
        assert_eq!(std::fs::read(&path).unwrap(), parked);

        let cells = state.game.cells();
        apply_move(&mut state, Direction::Left);
        assert_eq!(state.game.cells(), cells);
        assert!(state.game.keep_playing);
        assert_eq!(std::fs::read(&path).unwrap(), parked);

        let reloaded = PlayState::boot(path.clone());
        assert_eq!(overlay_message(&reloaded.game), Some("You win!"));
        assert!(!reloaded.game.keep_playing);
        drop(reloaded);

        apply_move(&mut state, Direction::Right);
        assert!(state.game.keep_playing);
        assert_eq!(
            saved(&path)["gameState"]["keepPlaying"].as_bool(),
            Some(true)
        );
        let resumed = PlayState::boot(path);
        assert!(resumed.game.keep_playing);
        assert_eq!(overlay_message(&resumed.game), None);
    }

    #[test]
    fn closing_keeps_the_in_progress_game() {
        let tmp = Tmp::new("quit");
        let path = tmp.path();
        let state = PlayState::boot(path.clone());
        let cells = state.game.cells();
        drop(state);
        match save::load(&path) {
            Loaded::Game { game, .. } => {
                assert_eq!(game.cells(), cells);
                assert!(!game.over);
            }
            other => panic!("quit cleared the game: {other:?}"),
        }
    }

    #[test]
    fn resumed_score_shows_plus_once_and_restart_shows_none() {
        let tmp = Tmp::new("plus");
        let path = tmp.path();
        let game = Game::from_save(origin(2), 100, false, false, false);
        save::write(&path, 100, Some(&game)).unwrap();
        let state = PlayState::boot(path);
        assert_eq!(state.seen_score, 0);
        assert_eq!(state.game.score, 100);
        let mut app = view_app(state);
        app.update();
        assert_eq!(plus_labels(&mut app), vec!["+100".to_string()]);
        {
            let world = app.world_mut();
            let mut tiles = world.query::<&TileSprite>();
            let sprites: Vec<_> = tiles
                .iter(world)
                .map(|TileSprite(sprite)| *sprite)
                .collect();
            assert!(!sprites.is_empty());
            assert!(sprites
                .iter()
                .all(|sprite| matches!(sprite, Sprite::Appear { .. })));
        }
        app.update();
        assert_eq!(plus_labels(&mut app), vec!["+100".to_string()]);

        {
            let mut state = app.world_mut().resource_mut::<PlayState>();
            assert_eq!(state.seen_score, 100);
            restart_game(&mut state);
            assert_eq!(state.seen_score, 100);
            assert_eq!(state.game.score, 0);
        }
        app.update();
        assert!(plus_labels(&mut app).is_empty());
        assert_eq!(app.world().resource::<PlayState>().seen_score, 0);
    }

    #[test]
    fn unreadable_save_keeps_the_session_in_memory() {
        let tmp = Tmp::new("unreadable");
        let path = tmp.path();
        std::fs::create_dir(&path).unwrap();
        let mut state = PlayState::boot(path.clone());
        assert!(state.save_path.is_none());
        assert_eq!(occupied(&state.game), 2);
        assert!(path.is_dir());
        restart_game(&mut state);
        assert!(path.is_dir());
    }

    #[test]
    fn failed_write_keeps_the_board_in_memory() {
        let tmp = Tmp::new("ro");
        let path = tmp.path();
        let game = Game::from_save(origin(2), 0, false, false, false);
        save::write(&path, 7, Some(&game)).unwrap();
        let mut state = PlayState::boot(path.clone());
        let parked = std::fs::read(&path).unwrap();
        let before = state.game.cells();
        let _unlock = Unlock(tmp.dir());
        let mut perms = std::fs::metadata(tmp.dir()).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(tmp.dir(), perms).unwrap();
        apply_move(&mut state, Direction::Right);
        assert_ne!(state.game.cells(), before);
        assert_eq!(state.best, 7);
        assert_eq!(std::fs::read(&path).unwrap(), parked);
    }

    #[test]
    fn unparseable_file_is_renamed_and_keeps_best() {
        let tmp = Tmp::new("bad");
        let path = tmp.path();
        let original = br#"{"bestScore" : 80, "gameState": {"grid":"#;
        std::fs::write(&path, original).unwrap();
        let state = PlayState::boot(path.clone());
        assert_eq!(state.best, 80);
        assert_eq!(occupied(&state.game), 2);
        assert_eq!(
            std::fs::read(path.with_extension("json.bad")).unwrap(),
            original
        );
        let file = saved(&path);
        assert_eq!(file["bestScore"].as_u64(), Some(80));
        assert!(file["gameState"].is_object());
        assert_eq!(file["gameState"]["score"].as_u64(), Some(0));
    }

    #[test]
    fn invalid_utf8_is_renamed_and_keeps_best() {
        let tmp = Tmp::new("utf8");
        let path = tmp.path();
        let original = b"\xff{\"bestScore\": 7, \"gameState\":";
        std::fs::write(&path, original).unwrap();
        let state = PlayState::boot(path.clone());
        assert_eq!(state.best, 7);
        assert_eq!(occupied(&state.game), 2);
        assert_eq!(
            std::fs::read(path.with_extension("json.bad")).unwrap(),
            original
        );
        assert_eq!(saved(&path)["bestScore"].as_u64(), Some(7));
    }

    #[test]
    fn invalid_game_is_renamed_and_keeps_best() {
        let tmp = Tmp::new("shape");
        let path = tmp.path();
        let original = br#"{"bestScore":15,"gameState":{"grid":"nope"}}"#;
        std::fs::write(&path, original).unwrap();
        let state = PlayState::boot(path.clone());
        assert_eq!(state.best, 15);
        assert_eq!(occupied(&state.game), 2);
        assert_eq!(
            std::fs::read(path.with_extension("json.bad")).unwrap(),
            original
        );
        assert_eq!(saved(&path)["bestScore"].as_u64(), Some(15));
        assert!(saved(&path)["gameState"].is_object());
    }

    #[test]
    fn rejected_file_stays_when_rename_fails() {
        let tmp = Tmp::new("rename");
        let path = tmp.path();
        let original = br#"{"bestScore": 21, "gameState":"#;
        std::fs::write(&path, original).unwrap();
        std::fs::create_dir(path.with_extension("json.bad")).unwrap();
        let state = PlayState::boot(path.clone());
        assert_eq!(state.best, 21);
        assert!(state.save_path.is_none());
        assert_eq!(occupied(&state.game), 2);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert!(path.with_extension("json.bad").is_dir());
    }
}

#[cfg(test)]
mod test_hook_tests {
    use super::*;
    use crate::rng::GameRng;
    use bevy::app::ScheduleRunnerPlugin;
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct Tmp(PathBuf);

    impl Tmp {
        fn new(name: &str) -> Self {
            static N: AtomicU64 = AtomicU64::new(0);
            let n = N.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir()
                .join(format!("twenty48-hook-{name}-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
            Self(dir)
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn hook_app(dir: &std::path::Path, state: PlayState) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins.set(ScheduleRunnerPlugin::run_once()));
        app.insert_resource(state);
        app.insert_resource(TestHook::open(dir).unwrap());
        app.add_systems(Update, test_hook);
        app
    }

    fn state_file(dir: &std::path::Path) -> serde_json::Value {
        let text = std::fs::read_to_string(dir.join("state.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn occupied(game: &Game) -> usize {
        game.cells().into_iter().filter(|cell| *cell != 0).count()
    }

    #[test]
    fn dump_writes_grid_score_and_best_without_a_move() {
        let tmp = Tmp::new("dump");
        let mut game = Game::new_empty();
        game.set(1, 0, 8);
        game.score = 12;
        let mut app = hook_app(&tmp.0, PlayState::ready(game, GameRng::new(), 30));
        std::fs::write(tmp.0.join("in"), "dump\nundo\n").unwrap();
        app.update();
        let file = state_file(&tmp.0);
        let grid: Vec<u32> = file["grid"]
            .as_array()
            .unwrap()
            .iter()
            .map(|cell| cell.as_u64().unwrap() as u32)
            .collect();
        let state = app.world().resource::<PlayState>();
        assert_eq!(grid, state.game.cells());
        assert_eq!(file["score"].as_u64(), Some(12));
        assert_eq!(file["best"].as_u64(), Some(30));
        assert_eq!(state.game.get(1, 0), 8);
    }

    #[test]
    fn script_and_socket_apply_moves_and_write_state() {
        let tmp = Tmp::new("play");
        let mut game = Game::new_empty();
        game.set(3, 0, 2);
        game.score = 40;
        let mut app = hook_app(&tmp.0, PlayState::ready(game, GameRng::new(), 77));
        std::fs::write(tmp.0.join("in"), "left\nundo\n").unwrap();
        app.update();
        {
            let state = app.world().resource::<PlayState>();
            assert_eq!(state.game.get(0, 0), 2, "left should slide the tile");
            assert_eq!(state.game.score, 40);
            assert_eq!(state.best, 77);
            let file = state_file(&tmp.0);
            assert_eq!(file["score"].as_u64(), Some(40));
            assert_eq!(file["best"].as_u64(), Some(77));
        }
        let parked = app.world().resource::<PlayState>().game.cells();
        app.update();
        assert_eq!(
            app.world().resource::<PlayState>().game.cells(),
            parked,
            "a later frame must not replay the script"
        );

        let mut stream = UnixStream::connect(tmp.0.join("sock")).unwrap();
        stream.write_all(b"new ga").unwrap();
        stream.flush().unwrap();
        app.update();
        assert_eq!(app.world().resource::<PlayState>().game.score, 40);

        stream.write_all(b"me\nframe\n").unwrap();
        stream.flush().unwrap();
        app.update();
        {
            let state = app.world().resource::<PlayState>();
            assert_eq!(state.game.score, 0, "new game should reset the score");
            assert_eq!(state.best, 77, "new game should keep best");
            assert_eq!(occupied(&state.game), 2);
            let file = state_file(&tmp.0);
            assert_eq!(file["score"].as_u64(), Some(0));
            assert_eq!(file["best"].as_u64(), Some(77));
            let grid: Vec<u32> = file["grid"]
                .as_array()
                .unwrap()
                .iter()
                .map(|cell| cell.as_u64().unwrap() as u32)
                .collect();
            assert_eq!(grid, state.game.cells());
        }
        let shots = {
            let mut query = app.world_mut().query::<&Screenshot>();
            query.iter(app.world()).count()
        };
        assert_eq!(shots, 1, "frame should request one Bevy screenshot");
        app.update();
        let shots = {
            let mut query = app.world_mut().query::<&Screenshot>();
            query.iter(app.world()).count()
        };
        assert_eq!(shots, 1, "frame should not repeat without a new command");
    }
}
