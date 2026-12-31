use std::time::Instant;

use hanji_configuration::definitions::Order as Command;
use hanji_configuration::description::{CursorOptions, Description};
use hanji_configuration::pipe::elements::{Element, ElementKind};
use hanji_configuration::pipe::order::{Act, Order};
use hanji_configuration::pipe::shape::Area;
use hanji_configuration::pipe::told::{Answer, Button, Mouse, MousePhase, Told, WindowState};
use hanji_configuration::terminal::colors::{Appearances, Colors};

use crate::accessibility::{ActOfAPress, ToldElements};
use crate::drawing::grid::Grid;
use crate::drawing::scene::{Movement, Scene, Situation, place_of_the_notice};
use crate::fonts::Fonts;
use crate::frames::Frames;
use crate::motion::Motion;
use crate::notices::Notices;
use crate::others::press::Chosen;
use crate::without_a_holder::{NUMBER_OF_THE_BUTTON, Places, Reason, WithoutAHolder};

const NUMBER_OF_THE_NOTICE: u32 = 3;
pub const FIRST_NUMBER_OF_OTHER_ELEMENTS: u32 = 16;

#[derive(Clone, PartialEq, Debug)]
pub enum Deed {
    Tell(Order),
    TryTheHolder,
}

#[derive(Debug)]
pub struct App {
    pub scene: Scene,
    pub fonts: Fonts,
    pub notices: Notices,
    pub motion: Motion,
    pub a_question_or_field_takes_the_keys: bool,
    pub place_of_the_terminals: Option<Area>,
    pub the_settings_cover_the_terminals: bool,
    pub holds_its_picture: bool,
    margin_of_a_terminal: f32,
    appearances: Appearances,
    cursor: CursorOptions,
    window: Option<WindowState>,
    frames: Frames,
    told_elements: ToldElements,
    without_a_holder: Option<WithoutAHolder>,
}

impl App {
    #[must_use]
    pub fn from(now: Instant) -> Self {
        Self {
            scene: Scene::default(),
            fonts: Fonts::default(),
            notices: Notices::default(),
            motion: Motion::from(now),
            a_question_or_field_takes_the_keys: false,
            place_of_the_terminals: None,
            the_settings_cover_the_terminals: false,
            holds_its_picture: false,
            margin_of_a_terminal: 0.0,
            appearances: Appearances::default(),
            cursor: CursorOptions::default(),
            window: None,
            frames: Frames::default(),
            told_elements: ToldElements::default(),
            without_a_holder: None,
        }
    }

    pub fn describe(&mut self, description: Description) {
        self.fonts.describe(description.fonts);
        self.margin_of_a_terminal = description.margin_of_a_terminal;
        self.appearances = description.appearances;
        self.cursor = description.cursor;
    }

    pub fn holder_is_tried_for_the_first_time(&mut self) {
        self.without_a_holder = Some(WithoutAHolder::during_the_first_try());
    }

    pub fn holder_was_not_reached(&mut self, reason: Reason) {
        self.without_a_holder = Some(WithoutAHolder::because_of(reason));
    }

    pub fn shell_was_not_started(&mut self, why: &'static str) {
        self.without_a_holder = Some(WithoutAHolder::that_says(why));
    }

    pub fn holder_was_reached(&mut self) {
        self.without_a_holder = None;
    }

    #[must_use]
    pub fn shows_why_it_has_no_holder(&self) -> bool {
        self.without_a_holder.is_some()
    }

    #[must_use]
    pub fn window(&self) -> Option<WindowState> {
        self.window
    }

    #[must_use]
    pub fn colors(&self) -> Option<Colors> {
        Some(*self.appearances.of(self.window?.appearance))
    }

    #[must_use]
    pub fn takes_a_picture(&self) -> bool {
        self.frames.takes_a_picture() && !self.holds_its_picture
    }

    #[must_use]
    pub fn waits_until_its_picture_is_drawn(&self) -> bool {
        self.frames.is_visible() && !self.frames.takes_a_picture()
    }

    #[must_use]
    pub fn takes_the_mouse(&self, mouse: Mouse, now: Instant) -> bool {
        self.is_on_a_notice(mouse, now)
            || self.what_stands_without_a_holder().is_some()
                && self
                    .place_of_the_terminals
                    .is_none_or(|area| area.holds(mouse.point))
    }

    #[must_use]
    pub fn takes_input(&self) -> bool {
        self.window
            .is_some_and(|window| window.is_active && window.is_visible)
    }

    pub fn take(&mut self, told: Told, now: Instant) -> Vec<Deed> {
        match told {
            Told::Window(state) => {
                self.window = Some(state);
                self.frames
                    .note_whether_the_window_is_visible(state.is_visible);
                Vec::new()
            }
            Told::Metrics(metrics) => {
                self.fonts.take(metrics);
                Vec::new()
            }
            Told::Drawn(answer) => {
                self.frames.note_what_was_drawn(answer);
                Vec::new()
            }
            Told::Key(_) | Told::Text(_) | Told::Composition(_) => {
                self.motion.note_a_key_or_output(now);
                Vec::new()
            }
            Told::Mouse(mouse) => self.take_the_mouse(mouse, now),
            Told::Pressed(NUMBER_OF_THE_BUTTON) => {
                let begins = self
                    .without_a_holder
                    .as_mut()
                    .is_some_and(WithoutAHolder::begins_a_try);
                begins.then_some(Deed::TryTheHolder).into_iter().collect()
            }
            Told::StartedAgain { .. } | Told::TheNotificationWasClicked(_) => {
                vec![Deed::Tell(Order::Act(Act::ShowTheWindow))]
            }
            Told::ModifierKey(_)
            | Told::Wheel(_)
            | Told::ThePointerLeft
            | Told::Chosen(_)
            | Told::Clipboard { .. }
            | Told::Pressed(_)
            | Told::Opened(_)
            | Told::ClipboardWritten(_)
            | Told::TheWindowWasClosed
            | Told::TheMenuEnded { .. }
            | Told::TheFolderPanelEnded { .. }
            | Told::AskedForTheMenuOf(_)
            | Told::WhatMacosAllows(_)
            | Told::TheFontsOfOneWidth(_)
            | Told::OfTheOtherWindow(_)
            | Told::TheKeysNotTaken(_)
            | Told::TheNotificationWasGiven(_) => Vec::new(),
        }
    }

    #[must_use]
    pub fn told_act_of(&self, number: u32) -> Option<ActOfAPress> {
        self.told_elements.act_of(number)
    }

    #[must_use]
    pub fn told_menu_of(&self, number: u32) -> Option<Command> {
        self.told_elements.menu_of(number)
    }

    #[must_use]
    pub fn told_elements_show(&self, computer: Chosen) -> bool {
        self.told_elements.show(computer)
    }

    pub fn picture_was_not_written(&mut self, number: u32) {
        self.frames.note_what_was_drawn(Answer {
            number,
            is_done: false,
        });
    }

    fn take_the_mouse(&mut self, mouse: Mouse, now: Instant) -> Vec<Deed> {
        let is_a_press = mouse.phase == MousePhase::Press;
        if is_a_press && !self.takes_input() {
            return Vec::new();
        }
        if is_a_press && mouse.button == Button::Left && self.is_on_a_notice(mouse, now) {
            self.notices.click_away(now);
            return Vec::new();
        }
        let Some(places) = self.places_without_a_holder() else {
            return Vec::new();
        };
        let begins = self
            .without_a_holder
            .as_mut()
            .is_some_and(|without| without.begins_a_try_with(mouse, &places));
        begins.then_some(Deed::TryTheHolder).into_iter().collect()
    }

    fn is_on_a_notice(&self, mouse: Mouse, now: Instant) -> bool {
        self.notices.shown(now).is_some()
            && self.situation(now).is_some_and(|situation| {
                place_of_the_notice(situation.size, &situation.grid).holds(mouse.point)
            })
    }

    fn what_stands_without_a_holder(&self) -> Option<WithoutAHolder> {
        self.without_a_holder
            .filter(|_| !self.the_settings_cover_the_terminals)
    }

    fn places_without_a_holder(&self) -> Option<Places> {
        self.what_stands_without_a_holder()?;
        let window = self.window?;
        let line = self.fonts.height_of_a_line_of_macos(1.0)?;
        let area = self
            .place_of_the_terminals
            .unwrap_or_else(|| Area::at_the_origin(window.size));
        Some(Places::within(area, line))
    }

    #[must_use]
    pub fn grid(&self) -> Option<Grid> {
        let grid = self.fonts.grid(self.window?.scale)?;
        Some(grid.with_a_margin_of(self.margin_of_a_terminal))
    }

    #[must_use]
    pub fn situation(&self, now: Instant) -> Option<Situation> {
        let window = self.window?;
        Some(Situation {
            size: window.size,
            grid: self.grid()?,
            font_size: self.fonts.size(),
            colors: *self.appearances.of(window.appearance),
            opacity: self.appearances.opacity,
            bold_is_bright: self.appearances.bold_is_bright,
            cursor: self.cursor,
            is_active: window.is_active,
            a_question_or_field_takes_the_keys: self.a_question_or_field_takes_the_keys,
            step: self.motion.step(now),
        })
    }

    pub fn orders_due(&mut self, now: Instant) -> Vec<Order> {
        let mut orders = Vec::new();
        if self.window.is_none() {
            return orders;
        }
        orders.extend(self.fonts.order());
        if let Some(notice) = self.fonts.notice_of_a_missing_family() {
            self.notices.tell_what_happened(notice, now);
        }
        self.notices.forget_what_left(now);
        let Some(situation) = self.situation(now) else {
            return orders;
        };
        if !self.frames.is_visible() {
            return orders;
        }
        let without_a_holder = self.scene_without_a_holder(&situation);
        let notice = self.notices.shown(now);
        let scene = without_a_holder.as_ref().unwrap_or(&self.scene);
        if self.takes_a_picture() {
            let picture = scene.picture(&situation, notice);
            orders.extend(self.frames.order_for(picture));
        }
        let shown = (
            self.elements(&situation, notice),
            &self.scene.acts_of_the_elements,
        );
        orders.extend(self.told_elements.order_for(shown, now));
        orders
    }

    fn scene_without_a_holder(&self, situation: &Situation) -> Option<Scene> {
        let without = self.what_stands_without_a_holder()?;
        let places = self.places_without_a_holder()?;
        let beside = if self.place_of_the_terminals.is_some() {
            self.scene.panels.as_slice()
        } else {
            &[]
        };
        let why = without.shapes(&places, &situation.colors);
        Some(Scene {
            panels: beside.iter().cloned().chain(why).collect(),
            above_the_terminals: self.scene.above_the_terminals.clone(),
            ..Scene::default()
        })
    }

    fn elements(&self, situation: &Situation, notice: Option<&str>) -> Vec<Element> {
        let stands = self.what_stands_without_a_holder();
        let shown = match (stands, self.places_without_a_holder()) {
            (Some(without), Some(places)) => without.elements(&places),
            (Some(_), None) | (None, _) => self
                .scene
                .terminals
                .iter()
                .map(|terminal| terminal.element(situation))
                .collect(),
        };
        let notice = notice.map(|text| Element {
            number: NUMBER_OF_THE_NOTICE,
            list: None,
            area: place_of_the_notice(situation.size, &situation.grid),
            label: text.to_owned(),
            has_a_menu: false,
            kind: ElementKind::Text,
        });
        let of_the_panels = self.scene.elements_of_the_panels.iter().cloned();
        of_the_panels.chain(shown).chain(notice).collect()
    }

    fn movement(&self, situation: &Situation) -> Movement {
        match self.without_a_holder {
            None => self.scene.movement(situation),
            Some(_) => Movement::default(),
        }
    }

    #[must_use]
    pub fn next_change(&self, now: Instant) -> Option<Instant> {
        let situation = self.situation(now).filter(|_| self.frames.is_visible())?;
        [
            self.motion.next_change(self.movement(&situation), now),
            self.notices.next_change(now),
            self.told_elements.next_change(),
        ]
        .into_iter()
        .flatten()
        .min()
    }
}
