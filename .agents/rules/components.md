# Component rules

## Lookup order (stop at the first that fits)

1. **`gpui_kit::component`** — the library ships ~70 modules: `button`, `input`, `select`, `combobox`, `checkbox`, `radio`, `switch`, `slider`, `form`, `table`, `list`, `virtual_list`, `tree`, `tab`, `sidebar`, `dialog`, `sheet`, `popover`, `menu`, `notification`, `alert`, `tooltip`, `progress`, `spinner`, `skeleton`, `empty`, `badge`, `tag`, `pagination`, `breadcrumb`, `description_list`, `setting`, `status_bar`, `chart`, `plot`, `date_picker`...
   Source: `~/.cargo/registry/src/*/gpui-component-1.1.0/src/`. Read the module before using it; do not guess builder methods.
2. **`crate::component`** — app-specific pieces already built (`page`).
3. **Inline in the view** — a one-off `div()` composition stays in the view file.
4. **New `component/<name>.rs`** — only when the same piece appears in 2+ views, or the user asks.

Never re-implement something step 1 already provides (custom button, custom table, custom modal...). If a library component lacks a needed option, wrap it in `component/`, do not fork it.

## Writing a component

- Pure render. Prefer a function returning an element (`pub fn page(title) -> Div`), or `#[derive(IntoElement)]` + `RenderOnce` when it needs builder options.
- No app state inside. Data comes in as arguments; events go out as callbacks (`on_click`, `on_change`).
- Stateful UI (focus, text input, scroll position, selection) lives in an `Entity` owned by the view, not in `component/`.
- Never call `features`, `services` or `data` from a component.
- One component per file; re-export from `component/mod.rs`.
- Doc comment (`///`) on the public fn/struct: what it is, how children are attached.

## Styling

- Colors only from the theme: `cx.theme().background`, `.foreground`, `.muted_foreground`, `.border`, `.primary`... No hex/rgb literals.
- Spacing and sizes with GPUI style helpers (`gap_4`, `p_6`, `text_sm`). Raw `px(..)` only for fixed chrome (sidebar width, window min size).
- Icons from `gpui_kit::assets::IconName`. The app loads `AllAssets`; no custom SVG unless it is missing there.
- Dark and Light themes must both look right. Theme switching goes through `Config::update`, never `Theme::change` directly.

## Behaviour

- Every interactive element has a stable `id` and a visible label, so it is keyboard-reachable and findable in tests (`window.find_by_label(..)`).
- UI tests: `window.click("<id>")` before `window.input` to focus the field; `InputState::focus` in a constructor is insufficient. Cross-view `cx.emit` events arrive after `window.update` ends, so assert in a separate update. Plain text is not in `find_by_label`: use a component with accessibility text or `.id(..).role(..).test_support().aria_label(..)` (`gpui_kit::base::TestSupportExt`).
- Long lists (> ~200 rows): `virtual_list` / `table` virtualization, not `children(iter)`.
- Loading → `spinner` / `skeleton`; empty → `empty`; error → `Notification::error` or `alert`. Do not leave blank screens.
- UI strings are Vietnamese, short, sentence case.

## Checklist before finishing UI work

- [ ] Reused a `gpui_kit::component` where one exists.
- [ ] No hard-coded colors.
- [ ] Works with keyboard only (Tab / arrows / Enter).
- [ ] A `#[gpui_kit::test]` covers the main interaction.
