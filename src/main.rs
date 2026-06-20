//! BSN 游戏主界面 — Bevy 0.19.0
//!
//! 使用 BSN (Bevy Scene Notation) 声明式构建 UI + Bevy States 页面切换。
//! 三个页面：主菜单、游戏中、配置。

use bevy::{app::AppExit, log::LogPlugin, prelude::*, text::FontSourceTemplate};

// ── 页面状态 ────────────────────────────────────────

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
enum GameScreen {
    #[default]
    MainMenu,
    Playing,
    Settings,
}

// ── 共享常量 ────────────────────────────────────────

const FONT: &str = "fonts/ark-pixel-12px-proportional-zh_cn.ttf";
const BG_DARK: Color = Color::srgb(0.08, 0.08, 0.12);
const BTN_NORMAL: Color = Color::srgb(0.15, 0.15, 0.2);
const BTN_DANGER: Color = Color::srgb(0.25, 0.1, 0.1);
const TEXT_PRIMARY: Color = Color::srgb(0.95, 0.85, 0.3);
const TEXT_BODY: Color = Color::srgb(0.9, 0.9, 0.9);

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "BSN 游戏主界面".into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(LogPlugin {
                    filter: "warn,icu_provider=error".into(),
                    ..default()
                }),
        )
        .init_state::<GameScreen>()
        .add_systems(Startup, spawn_camera)
        .add_systems(OnEnter(GameScreen::MainMenu), main_menu.spawn())
        .add_systems(OnEnter(GameScreen::Playing), playing_screen.spawn())
        .add_systems(OnEnter(GameScreen::Settings), settings_screen.spawn())
        .run();
}

// ── 摄像机 ──────────────────────────────────────────

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

// ═══════════════════════════════════════════════════════
//  主菜单
// ═══════════════════════════════════════════════════════

fn main_menu() -> impl SceneList {
    bsn_list![menu_root()]
}

fn menu_root() -> impl Scene {
    bsn! {
        DespawnOnExit::<GameScreen>(GameScreen::MainMenu)
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(24),
        }
        BackgroundColor(BG_DARK)
        Children [
            // 标题
            (
                Text("⚔ 冒险传说 ⚔")
                TextFont {
                    font: FontSourceTemplate::Handle(FONT),
                    font_size: px(48.0),
                }
                TextColor(TEXT_PRIMARY)
                Node { margin: UiRect::bottom(px(40)) }
            ),
            // 进入游戏
            (
                menu_button("进入游戏")
                on(|_click: On<Pointer<Press>>,
                    mut next: ResMut<NextState<GameScreen>>| {
                    info!(">>> 进入游戏");
                    next.set(GameScreen::Playing);
                })
            ),
            // 配置
            (
                menu_button("配置")
                on(|_click: On<Pointer<Press>>,
                    mut next: ResMut<NextState<GameScreen>>| {
                    info!(">>> 打开配置");
                    next.set(GameScreen::Settings);
                })
            ),
            // 退出
            (
                menu_button("退出")
                BackgroundColor(BTN_DANGER)
                on(|_click: On<Pointer<Press>>,
                    mut exit: MessageWriter<AppExit>| {
                    info!(">>> 退出游戏");
                    exit.write(AppExit::Success);
                })
            ),
        ]
    }
}

// ═══════════════════════════════════════════════════════
//  游戏中
// ═══════════════════════════════════════════════════════

fn playing_screen() -> impl SceneList {
    bsn_list![playing_root()]
}

fn playing_root() -> impl Scene {
    bsn! {
        DespawnOnExit::<GameScreen>(GameScreen::Playing)
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(24),
        }
        BackgroundColor(BG_DARK)
        Children [
            (
                Text("⚔ 冒险传说 ⚔")
                TextFont {
                    font: FontSourceTemplate::Handle(FONT),
                    font_size: px(48.0),
                }
                TextColor(TEXT_PRIMARY)
                Node { margin: UiRect::bottom(px(16)) }
            ),
            (
                Text("游戏进行中…")
                TextFont {
                    font: FontSourceTemplate::Handle(FONT),
                    font_size: px(36.0),
                }
                TextColor(TEXT_BODY)
                Node { margin: UiRect::bottom(px(40)) }
            ),
            (
                back_button("返回主菜单")
                on(|_click: On<Pointer<Press>>,
                    mut next: ResMut<NextState<GameScreen>>| {
                    info!("<<< 返回主菜单");
                    next.set(GameScreen::MainMenu);
                })
            ),
        ]
    }
}

// ═══════════════════════════════════════════════════════
//  配置
// ═══════════════════════════════════════════════════════

fn settings_screen() -> impl SceneList {
    bsn_list![settings_root()]
}

fn settings_root() -> impl Scene {
    bsn! {
        DespawnOnExit::<GameScreen>(GameScreen::Settings)
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(24),
        }
        BackgroundColor(BG_DARK)
        Children [
            (
                Text("配置")
                TextFont {
                    font: FontSourceTemplate::Handle(FONT),
                    font_size: px(48.0),
                }
                TextColor(TEXT_PRIMARY)
                Node { margin: UiRect::bottom(px(40)) }
            ),
            (
                Text("配置界面（占位）")
                TextFont {
                    font: FontSourceTemplate::Handle(FONT),
                    font_size: px(28.0),
                }
                TextColor(TEXT_BODY)
                Node { margin: UiRect::bottom(px(40)) }
            ),
            (
                back_button("返回主菜单")
                on(|_click: On<Pointer<Press>>,
                    mut next: ResMut<NextState<GameScreen>>| {
                    info!("<<< 返回主菜单");
                    next.set(GameScreen::MainMenu);
                })
            ),
        ]
    }
}

// ═══════════════════════════════════════════════════════
//  共享按钮组件
// ═══════════════════════════════════════════════════════

/// 主菜单按钮（深色底）
fn menu_button(label: &str) -> impl Scene {
    bsn! {
        Button
        Node {
            width: px(260),
            height: px(65),
            border: px(2),
            border_radius: px(10),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BorderColor::from(Color::srgb(0.5, 0.5, 0.5))
        BackgroundColor(BTN_NORMAL)
        Children [(
            Text(label)
            TextFont {
                font: FontSourceTemplate::Handle(FONT),
                font_size: px(36.0),
            }
            TextColor(TEXT_BODY)
        )]
    }
}

/// 返回按钮（小号，灰色调）
fn back_button(label: &str) -> impl Scene {
    bsn! {
        Button
        Node {
            width: px(220),
            height: px(50),
            border: px(1),
            border_radius: px(8),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BorderColor::from(Color::srgb(0.3, 0.3, 0.3))
        BackgroundColor(Color::srgb(0.12, 0.12, 0.18))
        Children [(
            Text(label)
            TextFont {
                font: FontSourceTemplate::Handle(FONT),
                font_size: px(28.0),
            }
            TextColor(Color::srgb(0.7, 0.7, 0.7))
        )]
    }
}
