use yew::prelude::*;

use super::reference::prose;
use crate::class;
use crate::code::CodeCard;

use sockel_yew023::{
    Button, ButtonVariant, Cluster, Dialog, Dismiss, Menu, MenuItem, Popover, Side, Stack, Switch,
    Tooltip,
};

/// The motion tokens, and leaving them out.
const SETUP: &str = r#"// style/_sockel.scss: slower entrances, or no motion at all
@forward "pkg:sockel-yew023" with (
    $motion: 200ms,
    $motion-slow: 260ms,
    // $omit: ("tokens.motion",),
);

// An app's own drawer, timed and eased as sockel's overlays are
.app-drawer {
    transition: transform var(--motion-slow) var(--ease-out);
}"#;

/// Each overlay, opened to show its entrance and closed to show its exit.
#[function_component]
pub fn MotionPage() -> Html {
    let popover = use_state(|| false);
    let dialog = use_state(|| false);
    let on = use_state(|| false);
    let pop_anchor = use_node_ref();
    let tip_anchor = use_node_ref();

    let toggle_popover = {
        let popover = popover.clone();
        Callback::from(move |_: MouseEvent| popover.set(!*popover))
    };
    let close_popover = {
        let popover = popover.clone();
        Callback::from(move |_: Dismiss| popover.set(false))
    };
    let open_dialog = {
        let dialog = dialog.clone();
        Callback::from(move |_: MouseEvent| dialog.set(true))
    };
    let close_dialog = {
        let dialog = dialog.clone();
        Callback::from(move |_: Dismiss| dialog.set(false))
    };
    let done = {
        let dialog = dialog.clone();
        Callback::from(move |_: MouseEvent| dialog.set(false))
    };
    let flip = {
        let on = on.clone();
        Callback::from(move |next: bool| on.set(next))
    };

    html! {
        <Stack>
            <p class={class::PROSE}>
                { prose("Overlays fade in as they appear: a popover or a menu grows from \
                   0.98 out of its anchor's side over `--motion` (160ms), a dialog rises 8px \
                   over `--motion-slow` (220ms) above a fading scrim, and a sheet slides up. \
                   Closing removes the overlay and returns focus at once; an inert copy plays \
                   the entrance back over `--motion-fast` (120ms). Buttons and rows ease \
                   their hover and press, a tooltip fades in after 80ms, and the Switch's \
                   thumb slides. Under `prefers-reduced-motion: reduce` every motion token is \
                   `0s`, so none of it moves.") }
            </p>
            <Cluster>
                <Button node_ref={pop_anchor.clone()} onclick={toggle_popover}>{ "A popover" }</Button>
                <Menu text={html! { "A menu" }} label="A menu">
                    <MenuItem>{ "Rename" }</MenuItem>
                    <MenuItem>{ "Copy link" }</MenuItem>
                </Menu>
                <Button variant={ButtonVariant::Primary} onclick={open_dialog}>{ "A dialog" }</Button>
                <Button node_ref={tip_anchor.clone()}>{ "A tooltip" }</Button>
                <Tooltip anchor={tip_anchor} text="After a beat" side={Side::Above} />
                <Switch on={*on} on_change={flip}>{ "A switch" }</Switch>
            </Cluster>
            <Popover anchor={pop_anchor} open={*popover} on_dismiss={close_popover} title="Popover">
                <p class={class::PROSE}>{ "On a phone, this is a sheet that slides up." }</p>
            </Popover>
            <Dialog open={*dialog} on_dismiss={close_dialog} title="A dialog"
                actions={html! { <Button variant={ButtonVariant::Primary} onclick={done}>{ "Done" }</Button> }}>
                <p class={class::PROSE}>{ "Focus is back on the button the moment this closes." }</p>
            </Dialog>
            <p class={class::PROSE}>
                { prose("The tokens are `$motion-fast`, `$motion`, `$motion-slow`, `$ease-out` and \
                   `$ease-in-out`, on `:root` as `--motion-fast` and the rest. The `enters`, \
                   `pops` and `hover-motion` mixins give an app's own surfaces the same \
                   motion, and `$omit: (\"tokens.motion\",)` leaves it all out.") }
            </p>
            <CodeCard code={SETUP} />
        </Stack>
    }
}
