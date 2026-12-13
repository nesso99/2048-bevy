//! Bevy window and board UI (v0.2).

use crate::input::{
    key_down_is_actionable, map_key, overlay_message, overlay_visible, GameInput, InputKey,
    Modifiers,
};
use crate::logic::{Direction, Game};
use crate::rng::GameRng;
use bevy::ecs::hierarchy::ChildOf;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonInput;
use bevy::input::ButtonState;
use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui_widgets::{observe, Activate, Button};
use bevy::window::Window;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayState>()
            .add_observer(pointer_click_restarts_game)
            .add_systems(Startup, (setup_window_title, setup_ui))
            .add_systems(Update, (keyboard_controls, sync_view));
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

#[derive(Component)]
struct RestartButton;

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
                        (
                            styled_button("New Game"),
                            RestartButton,
                            observe(new_game_activate),
                        ),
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
                                (
                                    styled_button("Try again"),
                                    RestartButton,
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
                                styled_button("Try again"),
                                RestartButton,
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
    state.game.keep_going();
}

fn try_again_activate(_: On<Activate>, mut state: ResMut<PlayState>) {
    restart_game(&mut state);
}

fn restart_game(state: &mut PlayState) {
    state.game = Game::new_game(&mut state.rng);
}

fn pointer_click_restarts_game(
    mut click: On<PointerClick>,
    buttons: Query<(), With<RestartButton>>,
    parents: Query<&ChildOf>,
    mut state: ResMut<PlayState>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    if buttons.get(click.entity).is_ok() {
        return;
    }
    let mut entity = click.entity;
    loop {
        if buttons.get(entity).is_ok() {
            restart_game(&mut state);
            click.propagate(false);
            return;
        }
        let Ok(parent) = parents.get(entity) else {
            return;
        };
        entity = parent.parent();
    }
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
    use bevy::picking::backend::{HitData, PointerHits};
    use bevy::picking::pointer::{Location, PointerAction, PointerButton, PointerId, PointerInput};
    use bevy::picking::prelude::DefaultPickingPlugins;
    use bevy::picking::PickingSystems;
    use bevy::ui_widgets::ButtonPlugin;
    use bevy::window::{PrimaryWindow, WindowPlugin, WindowRef};

    fn occupied_tiles(game: &Game) -> usize {
        (0..16).filter(|&i| game.get(i % 4, i / 4) != 0).count()
    }

    fn sentinel_state() -> PlayState {
        let rng = GameRng::new();
        let mut game = Game::new_empty();
        game.set(0, 0, 4);
        game.set(1, 0, 8);
        game.set(2, 0, 16);
        game.set(3, 0, 32);
        game.score = 48;
        PlayState {
            game,
            rng,
            best: 77,
        }
    }

    fn assert_restarted(state: &PlayState) {
        assert_eq!(state.best, 77, "restart should keep best score");
        assert_eq!(state.game.score, 0, "restart should reset score");
        assert_eq!(
            occupied_tiles(&state.game),
            2,
            "restart should deal two tiles"
        );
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
        app.add_observer(pointer_click_restarts_game);
        app.insert_resource(state);
        app
    }

    fn label_button_entities(world: &mut World, label: &str) -> (Entity, Entity) {
        for (text_entity, text) in world.query::<(Entity, &Text)>().iter(world) {
            if text.as_str() == label {
                let button = world
                    .get::<ChildOf>(text_entity)
                    .expect("label should have parent")
                    .parent();
                assert!(world.get::<Button>(button).is_some());
                return (text_entity, button);
            }
        }
        panic!("button with label {label:?} not found");
    }

    fn pointer_location(world: &mut World) -> Location {
        let window = world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .expect("primary window");
        let target = RenderTarget::Window(WindowRef::Entity(window))
            .normalize(Some(window))
            .expect("render target");
        Location {
            target,
            position: Vec2::new(60.0, 20.0),
        }
    }

    #[derive(Resource)]
    struct InjectedHits(Vec<(Entity, HitData)>);

    fn inject_hits(
        hits: Option<Res<InjectedHits>>,
        mut writer: MessageWriter<PointerHits>,
        window_q: Query<Entity, With<PrimaryWindow>>,
    ) {
        let Some(hits) = hits else {
            return;
        };
        let Ok(window) = window_q.single() else {
            return;
        };
        let _ = window;
        writer.write(PointerHits::new(PointerId::Mouse, hits.0.clone(), 0.5));
    }

    fn pointer_click_pick(app: &mut App, picks: Vec<(Entity, HitData)>) {
        app.insert_resource(InjectedHits(picks));
        app.add_systems(PreUpdate, inject_hits.in_set(PickingSystems::Backend));
        app.update();
        let location = pointer_location(app.world_mut());
        app.world_mut().write_message(PointerInput::new(
            PointerId::Mouse,
            location.clone(),
            PointerAction::Move { delta: Vec2::ZERO },
        ));
        app.update();
        app.world_mut().write_message(PointerInput::new(
            PointerId::Mouse,
            location.clone(),
            PointerAction::Press(PointerButton::Primary),
        ));
        app.update();
        app.world_mut().write_message(PointerInput::new(
            PointerId::Mouse,
            location,
            PointerAction::Release(PointerButton::Primary),
        ));
        app.update();
    }

    fn spawn_labeled_restart_button(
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
            children![(styled_button(label), RestartButton, observe(activate),)],
        ));
    }

    #[test]
    fn new_game_restarts_on_label_pointer_through_picking() {
        let mut app = pointer_test_app(sentinel_state());
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_labeled_restart_button(&mut commands, "New Game", new_game_activate);
        });
        app.update();
        let world = app.world_mut();
        let (label, button) = label_button_entities(world, "New Game");
        let window = world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .expect("primary window");
        let hit = HitData::new(window, 0.0, None, None);
        let _ = button;
        pointer_click_pick(&mut app, vec![(label, hit)]);
        assert_restarted(app.world().resource::<PlayState>());
    }

    #[test]
    fn new_game_restarts_on_button_node_pointer_through_picking() {
        let mut app = pointer_test_app(sentinel_state());
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_labeled_restart_button(&mut commands, "New Game", new_game_activate);
        });
        app.update();
        let world = app.world_mut();
        let (label, button) = label_button_entities(world, "New Game");
        let window = world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .expect("primary window");
        let hit = HitData::new(window, 0.0, None, None);
        let _ = label;
        pointer_click_pick(&mut app, vec![(button, hit)]);
        assert_restarted(app.world().resource::<PlayState>());
    }

    #[test]
    fn try_again_restarts_on_label_pointer_through_picking() {
        let mut state = sentinel_state();
        state.game.over = true;
        let mut app = pointer_test_app(state);
        app.add_systems(Startup, |mut commands: Commands| {
            spawn_labeled_restart_button(&mut commands, "Try again", try_again_activate);
        });
        app.update();
        let world = app.world_mut();
        let (label, button) = label_button_entities(world, "Try again");
        let window = world
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(world)
            .expect("primary window");
        let hit = HitData::new(window, 0.0, None, None);
        let _ = button;
        pointer_click_pick(&mut app, vec![(label, hit)]);
        let state = app.world().resource::<PlayState>();
        assert_restarted(state);
        assert!(!state.game.over, "try again should clear game-over");
    }
}
