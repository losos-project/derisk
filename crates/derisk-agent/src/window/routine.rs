//! The page of a routine: a prompt that runs on a schedule.

use derisk_gpui_kit::frame::Frame;
use derisk_words::t;
use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled as _, div, px};
use mcsapi_components_gpui::{Button, ButtonVariant, Input, ScrollArea, Switch, Textarea, toast};

use super::{Agent, Page, Pane, fields::Field, jobs::Job, nav::Nav};
use derisk_agent_core::routines;

impl Agent {
    /// Opens `id`'s page, with its name, prompt and schedule in the fields.
    pub(super) fn open_routine(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(routine) = self.routines.iter().find(|routine| routine.id == id) else {
            return;
        };
        let (name, prompt, schedule) = (
            routine.name.clone(),
            routine.prompt.clone(),
            routine.schedule.clone(),
        );
        Field::put(&self.forms.routine_name, &name, cx);
        Field::put(&self.forms.routine_prompt, &prompt, cx);
        Field::put(&self.forms.routine_schedule, &schedule, cx);
        self.page = Page::Routine(id.to_owned());
        self.pane = Pane::Center;
        cx.notify();
    }

    pub(super) fn routine_page(&mut self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(routine) = self
            .routines
            .iter()
            .find(|routine| routine.id == id)
            .cloned()
        else {
            self.page = Page::NewChat;
            return div().into_any_element();
        };
        let unit = routines::unit_name(&routine);
        let toggled = routine.id.clone();
        let enabled = Switch::new("routine-enabled", routine.enabled)
            .label(t!("Enabled"))
            .on_change(cx.listener(move |this, on: &bool, _, cx| {
                let on = *on;
                if let Some(stored) = this.routines.iter_mut().find(|r| r.id == toggled) {
                    stored.enabled = on;
                }
                cx.notify();
            }));
        let (save_id, run_id, delete_id) =
            (routine.id.clone(), routine.id.clone(), routine.id.clone());
        let buttons = div()
            .flex()
            .gap(px(8.0))
            .child(
                Button::new(t!("Save")).on_click(cx.listener(move |this, _, _, cx| {
                    this.save_routine(&save_id, cx);
                })),
            )
            .child(
                Button::new(t!("Run now"))
                    .variant(ButtonVariant::Secondary)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.run_routine_now(&run_id, cx);
                    })),
            )
            .child(
                Button::new(t!("Delete"))
                    .variant(ButtonVariant::Destructive)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.delete_routine(&delete_id, cx);
                    })),
            );
        let content = div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .max_w(px(720.0))
            .child(Nav::heading(cx, t!("Routine")))
            .child(Nav::note(
                cx,
                t!(
                    "Runs as the systemd user timer %{unit}.timer and opens a new chat each time.",
                    unit
                ),
            ))
            .child(Nav::label(cx, t!("Name")))
            .child(Input::new(&self.forms.routine_name).width(360.0))
            .child(Nav::label(cx, t!("Prompt")))
            .child(Textarea::new(&self.forms.routine_prompt).rows(6))
            .child(Nav::label(cx, t!("Schedule")))
            .child(Nav::note(
                cx,
                t!("A systemd calendar expression: daily, hourly, Mon..Fri 09:00, *-*-* 18:30."),
            ))
            .child(Input::new(&self.forms.routine_schedule).width(240.0))
            .child(div().flex().child(enabled))
            .children(routine.last_run.map(|last| {
                Nav::note(
                    cx,
                    t!("Last run %{last}", last = last.format("%Y-%m-%d %H:%M UTC")),
                )
            }))
            .child(div().mt(px(12.0)).child(buttons));
        ScrollArea::down("routine-scroll")
            .bar_outside(Frame::BESIDE)
            .child(content)
            .into_any_element()
    }

    /// The routine `id` with what the fields hold.
    fn edited_routine(
        &self,
        id: &str,
        cx: &Context<Self>,
    ) -> Option<derisk_agent_core::store::Routine> {
        let mut routine = self
            .routines
            .iter()
            .find(|routine| routine.id == id)?
            .clone();
        routine.name = Field::get(&self.forms.routine_name, cx);
        routine.prompt = Field::get(&self.forms.routine_prompt, cx);
        routine.schedule = Field::get(&self.forms.routine_schedule, cx);
        Some(routine)
    }

    fn save_routine(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(saved) = self.edited_routine(id, cx) else {
            return;
        };
        let result = self.store.update_routines(|routines| {
            if let Some(stored) = routines.iter_mut().find(|stored| stored.id == saved.id) {
                *stored = saved.clone();
            }
        });
        self.report(result);
        self.reload();
        let store = self.store.clone();
        let name = saved.name.clone();
        self.spawn_job(move || Job::Routine {
            result: routines::install(&saved, &store)
                .map(|()| {
                    if saved.enabled {
                        t!("Timer installed")
                    } else {
                        t!("Timer off")
                    }
                    .to_owned()
                })
                .map_err(|error| derisk_agent_core::describe(&error)),
            name,
        });
        cx.notify();
    }

    fn run_routine_now(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(routine) = self.edited_routine(id, cx) else {
            return;
        };
        let store = self.store.clone();
        let (routine_id, name) = (routine.id.clone(), routine.name.clone());
        self.spawn_job(move || Job::Routine {
            result: routines::run(&store, &routine_id)
                .map(|_| t!("Finished; its chat is in the left column").to_owned())
                .map_err(|error| derisk_agent_core::describe(&error)),
            name: name.clone(),
        });
        toast(
            cx,
            routine.name,
            Some(t!("Running in the background").into()),
        );
    }

    fn delete_routine(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(doomed) = self.edited_routine(id, cx) else {
            return;
        };
        let result = self
            .store
            .update_routines(|routines| routines.retain(|stored| stored.id != doomed.id));
        self.report(result);
        self.reload();
        self.page = Page::NewChat;
        let name = doomed.name.clone();
        self.spawn_job(move || Job::Routine {
            result: routines::uninstall(&doomed)
                .map(|()| t!("Removed").to_owned())
                .map_err(|error| derisk_agent_core::describe(&error)),
            name,
        });
        cx.notify();
    }
}
