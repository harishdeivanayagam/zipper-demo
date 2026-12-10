use crate::components::action_button::ActionButtonProps;
use zipper::core::*;
use zipper::{page, view};
use zipper::ui::{
    Alert, AlertDialog, AspectRatio, Avatar, Badge, Breadcrumb, Button, ButtonGroup, Card, Carousel,
    Checkbox, CodeBlock, Collapsible, Combobox, Command, Dialog, Drawer, DropdownMenu, Empty, Field,
    HoverCard, Input, InputGroup, InputOtp, Item, Kbd, Label, Message, MessageScroller, NativeSelect,
    NavigationMenu, Pagination, Popover, Progress, RadioGroup, ScrollArea, Section, Select, Separator,
    Sheet, Skeleton, Slider, Spinner, Switch, Textarea, ToastContainer, ToastTrigger, Toggle, Tooltip,
};
use zipper::ui::{
    AlertProps, AlertDialogProps, AspectRatioProps, AvatarProps, BadgeProps, BreadcrumbProps,
    ButtonGroupProps, ButtonProps, CardProps, CarouselProps, CheckboxProps, CodeBlockProps,
    CollapsibleProps, ComboboxProps, CommandProps, DialogProps, DrawerProps, DropdownMenuProps,
    EmptyProps, FieldProps, HoverCardProps, InputGroupProps, InputOtpProps, InputProps, ItemProps,
    KbdProps, LabelProps, MessageProps, MessageScrollerProps, NativeSelectProps,
    NavigationMenuProps, PaginationProps, PopoverProps, ProgressProps, RadioGroupProps,
    ScrollAreaProps, SectionProps, SelectProps, SeparatorProps, SheetProps, SkeletonProps,
    SliderProps, SpinnerProps, SwitchProps, TextareaProps, ToastContainerProps, ToastTriggerProps,
    ToggleProps, TooltipProps,
};

#[page]
pub fn page(_ctx: PageCtx) -> View {
    let code = "function greet(name: string) {\n  return `hello ${name}`;\n}";

    view! {
        <div class="mx-auto max-w-4xl space-y-10 p-8">
            <h1 class="text-2xl font-bold text-slate-900">
                "zipper::ui — shadcn kit "
                <Badge label="tag-form ✓" color="green" />
            </h1>

            <Section title="Button">
                <div class="flex flex-wrap items-center gap-2">
                    <Button label="Default" variant="default" />
                    <Button label="Secondary" variant="secondary" />
                    <Button label="Outline" variant="outline" />
                    <Button label="Ghost" variant="ghost" />
                    <Button label="Destructive" variant="destructive" />
                    <Button label="Link" variant="link" />
                </div>
            </Section>

            <Section title="Badge">
                <div class="flex flex-wrap items-center gap-2">
                    <Badge label="default" color="" />
                    <Badge label="secondary" color="secondary" />
                    <Badge label="destructive" color="destructive" />
                    <Badge label="outline" color="outline" />
                    <Badge label="success" color="green" />
                </div>
            </Section>

            <Section title="Input / Textarea / Field / InputGroup / NativeSelect / Select">
                <div class="grid gap-6">
                    <Input name="demo-input" placeholder="Your name…" extra="" />
                    <Field label="Email" description="We will never share it." error="">
                        <Input name="demo-email" placeholder="you@example.com" extra="" />
                    </Field>
                    <Textarea name="demo-notes" placeholder="Notes…" rows="3" extra="" />
                    <InputGroup name="demo-price" placeholder="0.00" before="$" after="USD" />
                    <NativeSelect name="demo-native" selected="Banana" options="Apple,Banana,Cherry" />
                    <Select name="demo-select" selected="Balanced" options="Fast,Balanced,Quality" />
                </div>
            </Section>

            <Section title="Checkbox / Switch / RadioGroup / Slider / Progress">
                <div class="grid gap-6">
                    <Checkbox label="Email notifications" checked="true" name="notify" />
                    <Switch checked="true" name="dark-mode" />
                    <RadioGroup name="plan" selected="Pro" options="Free,Pro,Team" />
                    <Slider name="volume" value="60" min="0" max="100" />
                    <Progress value="64" />
                </div>
            </Section>

            <Section title="Tabs">
                { zipper::ui::tabs(vec![
                    ("account", "Account", view! { <p>"Manage your account settings here."</p> }),
                    ("password", "Password", view! { <p>"Change your password here."</p> }),
                    ("sessions", "Sessions", view! { <p>"Active sessions on your account."</p> }),
                ]) }
            </Section>

            <Section title="Accordion">
                { zipper::ui::accordion(vec![
                    ("What is zipper?", view! { <p>"A Rust full-stack framework: SSR + hydration, reactive state, vanilla JS."</p> }),
                    ("Is it fast?", view! { <p>"No WASM, no framework runtime shipped to the client — just a tiny hydrator."</p> }),
                ]) }
            </Section>

            <Section title="Collapsible / Toggle / ToggleGroup">
                <div class="flex flex-wrap items-center gap-4">
                    <Collapsible trigger_label="Show details">
                        <p class="pt-2 text-sm text-slate-600">"Hidden content lives here."</p>
                    </Collapsible>
                    <Toggle label="Pressed" pressed="false" />
                    { zipper::ui::toggle_group(vec!["Bold", "Italic", "Underline"], false) }
                    { zipper::ui::toggle_group(vec!["Mon", "Wed", "Fri"], true) }
                </div>
            </Section>

            <Section title="Dialog / AlertDialog / Sheet / Drawer">
                <div class="flex flex-wrap items-center gap-3">
                    <Dialog trigger_label="Open dialog" title="Example dialog" variant="">
                        <p>"This dialog was rendered on the server and hydrated by zipper's runtime."</p>
                    </Dialog>
                    <AlertDialog trigger_label="Delete item" title="Are you sure?" description="This action cannot be undone." confirm_label="Continue" cancel_label="Cancel" />
                    <Sheet side="right" trigger_label="Open sheet" title="Settings">
                        <p>"Sheet content slides in from the right."</p>
                    </Sheet>
                    <Drawer trigger_label="Open drawer" title="Bottom drawer">
                        <p>"Drawers slide up from the bottom."</p>
                    </Drawer>
                </div>
            </Section>

            <Section title="Popover / Tooltip / HoverCard / DropdownMenu / ContextMenu / Menubar">
                <div class="flex flex-wrap items-center gap-3">
                    <Popover trigger_label="Popover">
                        <p>"Popovers anchor to their trigger and close on outside click."</p>
                    </Popover>
                    <Tooltip trigger_label="Hover me" text="Tooltips are pure CSS-positioned." />
                    <HoverCard trigger_label="@harish">
                        <p>"Hover cards show a preview on hover."</p>
                    </HoverCard>
                    <DropdownMenu trigger_label="Actions" variant="">
                        <button type="button" class="zk-menu-item">"Edit"</button>
                        <button type="button" class="zk-menu-item">"Duplicate"</button>
                        <div class="zk-menu-sep"></div>
                        <button type="button" class="zk-menu-item">"Archive"</button>
                    </DropdownMenu>
                    { zipper::ui::context_menu(view! { <div class="rounded-md border border-dashed border-slate-300 px-6 py-4 text-sm text-slate-500">"Right-click here"</div> }, vec![("Cut", ""), ("Copy", ""), ("Paste", "")]) }
                    { zipper::ui::menubar(vec![("File", vec![("New", ""), ("Open", ""), ("-", ""), ("Exit", "")]), ("Help", vec![("Docs", ""), ("About", "")])]) }
                </div>
            </Section>

            <Section title="Command / Combobox">
                <div class="grid gap-6">
                    <Command placeholder="Type to search components…" items="accordion,alert,button,checkbox,dialog,select" />
                    <Combobox name="framework" placeholder="Pick a framework…" options="zipper,next,svelte" />
                </div>
            </Section>

            <Section title="Table / DataGrid">
                <div class="grid gap-6">
                    { zipper::ui::table(vec!["Name", "Role", "Status"], vec![
                        "Harish|admin|active".split('|').map(String::from).collect(),
                        "Ada|editor|active".split('|').map(String::from).collect(),
                        "Alan|viewer|disabled".split('|').map(String::from).collect(),
                    ]) }
                </div>
            </Section>

            <Section title="Carousel / Avatar / Item / Empty">
                <div class="grid gap-6">
                    <Carousel>
                        <div class="flex gap-4">
                            <div class="h-28 w-44 shrink-0 bg-slate-200"></div>
                            <div class="h-28 w-44 shrink-0 bg-slate-300"></div>
                            <div class="h-28 w-44 shrink-0 bg-slate-200"></div>
                            <div class="h-28 w-44 shrink-0 bg-slate-300"></div>
                        </div>
                    </Carousel>
                    <div class="flex items-center gap-4">
                        <Avatar src="https://i.pravatar.cc/80?u=zk" fallback="H" size="40" />
                        <Avatar src="" fallback="ZK" size="40" />
                        <Item title="Item title" description="Item description">
                            <zipper::ui::icons::pi::PiGear />
                        </Item>
                        <Empty title="No results" description="Try a different search term." />
                    </div>
                </div>
            </Section>

            <Section title="Alert / Kbd / Separator / Skeleton / Spinner / OTP / Aspect">
                <div class="grid gap-6">
                    <Alert title="Heads up!" description="You can add components to your app using the CLI." variant="" />
                    <Alert title="Something went wrong" description="Your session has expired. Please log in again." variant="destructive" />
                    <div class="flex items-center gap-2">
                        <Kbd key="⌘" />
                        <Kbd key="K" />
                        <Separator vertical="" />
                        <Spinner />
                        <Skeleton width="200" height="20" />
                    </div>
                    <InputOtp name="otp" length="6" />
                    <div class="max-w-xl">
                        <AspectRatio ratio="1.7778">
                            <div class="w-full h-full bg-slate-200"></div>
                        </AspectRatio>
                    </div>
                </div>
            </Section>

            <Section title="Toast / Message / CodeBlock / Breadcrumb / Pagination">
                <div class="grid gap-6">
                    <div class="flex items-center gap-2">
                        <ToastTrigger label="Show toast" message="Event has been created" variant="success" />
                        <ToastTrigger label="Error toast" message="Something broke" variant="destructive" />
                        <ToastContainer />
                    </div>
                    <MessageScroller height="120">
                        <div>
                            { zipper::ui::message("them", "Hey! Is zipper production-ready?") }
                            { zipper::ui::message("me", "Shipping it as we speak.") }
                        </div>
                    </MessageScroller>
                    <CodeBlock code={code.to_string()} language="typescript" title="greet.ts" />
                    <Breadcrumb items="Home|/,Components|,Button|" />
                    <Pagination current="2" total="5" />
                </div>
            </Section>
        </div>
    }
}
