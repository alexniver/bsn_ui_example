# Bevy 0.19.0 UI 使用指南

基于 Bevy 0.19.0 官方 examples 总结。

## 1. 核心概念

### 1.1 摄像机

Bevy 0.19 使用 `Camera2d` 渲染 UI，不再需要单独的 UI 摄像机：

```rust
commands.spawn(Camera2d);
```

### 1.2 Node — 布局基石

`Node` 是所有 UI 元素的基础组件，采用 CSS Flexbox/Grid 模型：

```rust
Node {
    width: percent(100),    // Val::Percent(100.0)
    height: px(65),         // Val::Px(65.0)
    display: Display::Flex, // 或 Display::Grid, Display::Block
    flex_direction: FlexDirection::Column,
    align_items: AlignItems::Center,
    justify_content: JustifyContent::Center,
    position_type: PositionType::Absolute, // 绝对定位
    margin: UiRect::all(px(12.0)),
    padding: UiRect::axes(px(5), px(1)),
    border: UiRect::all(px(5)),
    border_radius: BorderRadius::MAX,
    row_gap: px(10),
    column_gap: px(10),
    ..default()
}
```

**布局辅助函数**:
- `px(150.0)` — 像素值
- `percent(100.0)` — 百分比
- `auto()` — 自动
- `UiRect::all()` / `UiRect::axes()` / `UiRect::horizontal()` / `UiRect::vertical()`

### 1.3 文字 (Text)

```rust
// 基本文字
commands.spawn((
    Text::new("Hello Bevy!"),
    TextFont {
        font: asset_server.load("fonts/FiraSans-Bold.ttf").into(),
        font_size: FontSize::Px(33.0),
        ..default()
    },
    TextColor(Color::srgb(0.9, 0.9, 0.9)),
    TextShadow::default(),
));

// 多段文字 (TextSpan)
commands
    .spawn((Text::new("FPS: "), TextFont { ... }))
    .with_child((TextSpan::default(), TextFont { ... }, FpsText));
```

### 1.4 样式组件

| 组件 | 用途 |
|------|------|
| `BackgroundColor(Color)` | 背景色 |
| `BorderColor` | 边框颜色（四边可不同） |
| `BorderRadius` | 圆角 |
| `BoxShadow` | 阴影 |
| `Outline` | 外轮廓 |

## 2. 按钮交互 — 两种方式

### 2.1 系统查询方式（传统）

```rust
// 创建按钮
commands.spawn((
    Button,
    Node { width: px(150), height: px(65), ..default() },
    BackgroundColor(NORMAL_BUTTON),
    BorderColor::all(Color::BLACK),
    children![(Text::new("Click"), TextFont { ..default() }, TextColor(WHITE))]
));

// 响应交互
fn button_system(
    mut query: Query<
        (&Interaction, &mut BackgroundColor, &mut BorderColor),
        Changed<Interaction>,
    >,
) {
    for (interaction, mut color, mut border) in &mut query {
        match *interaction {
            Interaction::Pressed => { *color = PRESSED.into(); }
            Interaction::Hovered => { *color = HOVERED.into(); }
            Interaction::None => { *color = NORMAL.into(); }
        }
    }
}
```

### 2.2 观察者方式（Bevy 0.19 推荐，experimental widgets）

```rust
// 使用 bevy_ui_widgets 的 Button 组件
commands.spawn((
    Button,  // 来自 ui_widgets
    Node { .. },
    observe(|_activate: On<Activate>| {
        info!("Button clicked!");
    }),
));
```

## 3. BSN (Bevy Scene Notation) — 声明式 UI

BSN 是 Bevy 0.19 引入的声明式场景构建宏，特别适合 UI：

```rust
use bevy::prelude::*;

fn my_button(label: &str) -> impl Scene {
    bsn! {
        Button
        Node {
            width: px(150),
            height: px(65),
            border: px(5),
            border_radius: BorderRadius::MAX,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
        }
        BorderColor::from(Color::BLACK)
        BackgroundColor(Color::srgb(0.15, 0.15, 0.15))
        Children [(
            Text(label)
            TextFont {
                font: FontSourceTemplate::Handle("fonts/FiraSans-Bold.ttf"),
                font_size: px(33.0),
            }
            TextColor(Color::srgb(0.9, 0.9, 0.9))
        )]
    }
}

// 组合成完整场景
fn scene() -> impl SceneList {
    bsn_list![
        Camera2d,
        bsn! {
            Node { width: percent(100), height: percent(100), .. }
            Children [
                (my_button("Button 1")),
                (my_button("Button 2")),
            ]
        }
    ]
}

// 在 App 中使用
app.add_systems(Startup, scene.spawn());
```

**BSN 语法要点**:
- `bsn! { ... }` 返回 `impl Scene`
- `bsn_list![...]` 返回 `impl SceneList`
- 组件直接罗列，无需括号包裹
- 子实体用 `Children[...]`
- `@EntityName` 缓存实体引用
- `on(|event: On<...>| ...)` 附加观察者
- `FontSourceTemplate::Handle("path")` 通过 asset path 引用字体（无需传 `&AssetServer`）

## 4. 完整示例：游戏主界面

```rust
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, main_menu.spawn())
        .add_systems(Update, handle_menu_actions)
        .run();
}

fn main_menu() -> impl SceneList {
    bsn_list![Camera2d, menu_root()]
}

fn menu_root() -> impl Scene {
    bsn! {
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(20),
        }
        BackgroundColor(Color::srgb(0.1, 0.1, 0.15))
        Children [
            (menu_button("进入游戏", MenuAction::EnterGame)),
            (menu_button("设置", MenuAction::Settings)),
            (menu_button("退出", MenuAction::Exit)),
        ]
    }
}

// ... 按钮定义和交互处理
```

## 5. 常用模式总结

| 需求 | 实现 |
|------|------|
| 居中单个元素 | `align_items::Center` + `justify_content::Center` |
| 垂直排列 | `flex_direction: FlexDirection::Column` + `row_gap` |
| 水平排列 | `flex_direction: FlexDirection::Row` + `column_gap` |
| 绝对定位 | `position_type: PositionType::Absolute` + `left/top/right/bottom` |
| 填满窗口 | `width: percent(100), height: percent(100)` |
| 字体加载 | `FontSourceTemplate::Handle("fonts/xxx.ttf")` |
| 子实体 | `Children[...]` 或 `.with_children(...)` |
| 状态传递 | `#[derive(Resource)]` + `ResMut` |
| 观察者 | `observe(...)` 或 `on(...)` 在 BSN 中 |

## 6. Bevy 0.19 关键变化 (相对之前版本)

- `Camera2d` 替代了 `Camera2dBundle` (ECS 模式)
- 不需要单独的 UI camera
- `children!` 宏简化子实体创建
- BSN 声明式场景构建
- `observe` / `on` 观察者模式处理事件
- `impl Scene` / `impl SceneList` 作为可组合场景单元
