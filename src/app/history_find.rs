//! Finding rides in History: a search over what a ride is called, where and
//! when it was ridden, and filters for its kind, when and how long.

use super::*;

/// Which rides, by what they followed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Kind {
    #[default]
    All,
    Workouts,
    Free,
}

/// Which rides, by when they were ridden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum When {
    #[default]
    Any,
    /// The last so many days, today being the last of them.
    Days(i64),
    Year(i32),
}

impl When {
    fn label(self) -> String {
        match self {
            When::Any => "Any time".into(),
            When::Days(n) => format!("Last {n} days"),
            When::Year(y) => y.to_string(),
        }
    }

    fn has(self, date: NaiveDate, today: NaiveDate) -> bool {
        match self {
            When::Any => true,
            When::Days(n) => date > today - Duration::days(n),
            When::Year(y) => date.year() == y,
        }
    }
}

/// Which rides, by how long they took.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Length {
    #[default]
    Any,
    Short,
    Middle,
    Long,
}

impl Length {
    const ALL: [Length; 4] = [Length::Any, Length::Short, Length::Middle, Length::Long];

    fn label(self) -> &'static str {
        match self {
            Length::Any => "Any length",
            Length::Short => "Under 45 min",
            Length::Middle => "45 to 90 min",
            Length::Long => "Over 90 min",
        }
    }

    /// Judged on the minutes the row shows, so "45 min" is never "under".
    fn has(self, secs: f32) -> bool {
        let min = (secs / 60.0).round();
        match self {
            Length::Any => true,
            Length::Short => min < 45.0,
            Length::Middle => (45.0..=90.0).contains(&min),
            Length::Long => min > 90.0,
        }
    }
}

/// What History is narrowed down to: everything, until the rider says.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Find {
    text: String,
    kind: Kind,
    when: When,
    length: Length,
}

impl Find {
    /// Whether it leaves any ride out.
    pub(super) fn on(&self) -> bool {
        !self.text.trim().is_empty()
            || self.kind != Kind::All
            || self.when != When::Any
            || self.length != Length::Any
    }

    /// The rides it finds, as places in `history`, newest first. `route`
    /// gives a ride's route by name, and `kind` a workout's (Threshold...).
    pub(super) fn rides(
        &self,
        history: &[Summary],
        today: NaiveDate,
        route: impl Fn(&Summary) -> Option<String>,
        kind: impl Fn(&str) -> Option<&'static str>,
    ) -> Vec<usize> {
        let wanted = words(&self.text);
        let found = |h: &Summary| {
            let kind_fits = match self.kind {
                Kind::All => true,
                Kind::Workouts => h.workout_id.is_some(),
                Kind::Free => h.workout_id.is_none(),
            };
            let date = h.start.date_naive();
            if !kind_fits || !self.when.has(date, today) || !self.length.has(h.secs) {
                return false;
            }
            wanted.is_empty() || {
                let said = words(&format!(
                    "{} {} {} {} {} {}",
                    h.name,
                    route(h).unwrap_or_default(),
                    h.workout_id.as_deref().and_then(&kind).unwrap_or_default(),
                    text::long_date(date),
                    // As the row's tags say it.
                    if h.ftp_estimate.is_some() { "FTP" } else { "" },
                    if h.lthr_estimate.is_some() {
                        "threshold HR"
                    } else {
                        ""
                    },
                ));
                wanted.iter().all(|w| said.iter().any(|s| fits(w, s)))
            }
        };
        (0..history.len())
            .rev()
            .filter(|&i| found(&history[i]))
            .collect()
    }

    /// The row to find rides with. `years` are those there are rides from,
    /// newest first, and `count` says how many of them were found.
    pub(super) fn bar(&mut self, ui: &mut egui::Ui, years: &[i32], count: &str) {
        ui.horizontal(|ui| {
            // The search gives way first on a narrow window.
            let width = (ui.available_width() - 700.0).clamp(150.0, 280.0);
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.text)
                    .hint_text("Name, route or date…")
                    .margin(egui::Margin::symmetric(8, 4))
                    .align(Align2::LEFT_CENTER)
                    .desired_width(width),
            );
            // Not while typing: it would cover the rides found.
            if !field.has_focus() {
                field.clone().on_hover_text(
                    "Search for a name, route, kind of workout or date: “threshold”, “alpe”, \
                     “9 dec”, “october 2026” (Ctrl+F)",
                );
            }
            let find = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::F);
            if ui.input_mut(|i| i.consume_shortcut(&find)) {
                field.request_focus();
            }
            segmented(
                ui,
                &mut self.kind,
                &[
                    (Kind::All, "All", ""),
                    (Kind::Workouts, "Workouts", ""),
                    (
                        Kind::Free,
                        "Free rides",
                        "Rides without a workout: a route, a slope you set or a heart rate to hold",
                    ),
                ],
            );
            fixed_menu(ui, 128.0, self.when.label(), |ui| {
                ui.set_min_width(130.0);
                let spans = [When::Any, When::Days(30), When::Days(90)];
                for w in (spans.into_iter()).chain(years.iter().map(|&y| When::Year(y))) {
                    if ui.selectable_label(self.when == w, w.label()).clicked() {
                        self.when = w;
                        ui.close();
                    }
                }
            });
            fixed_menu(ui, 124.0, self.length.label(), |ui| {
                ui.set_min_width(130.0);
                for l in Length::ALL {
                    if ui.selectable_label(self.length == l, l.label()).clicked() {
                        self.length = l;
                        ui.close();
                    }
                }
            });
            if self.on() {
                if ui.button("Clear").clicked() {
                    *self = Find::default();
                }
                ui.label(RichText::new(count).color(theme::TEXT_DIM));
            }
        });
    }
}

/// The words of `s`, small and without accents: "Col d'Izoard · 14 km" is
/// col, d, izoard, 14 and km.
fn words(s: &str) -> Vec<String> {
    let plain = |c: char| match c {
        'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
        'ç' => 'c',
        'è' | 'é' | 'ê' | 'ë' => 'e',
        'ì' | 'í' | 'î' | 'ï' => 'i',
        'ñ' => 'n',
        'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
        'ù' | 'ú' | 'û' | 'ü' => 'u',
        '×' => 'x',
        c => c,
    };
    let small: String = s.to_lowercase().chars().map(plain).collect();
    small
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Whether the word searched for is the word said: any part of it will do,
/// but a day of the month must be that day ("9 dec" is not the 19th), and a
/// year its beginning.
fn fits(wanted: &str, said: &str) -> bool {
    if !wanted.chars().all(|c| c.is_ascii_digit()) {
        said.contains(wanted)
    } else if wanted.len() <= 2 {
        said == wanted
    } else {
        said.starts_with(wanted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone as _;

    fn ride(name: &str, workout: Option<&str>, day: (i32, u32, u32), min: f32) -> Summary {
        let mut s = ride::summarize(
            &[],
            ride::SummaryMeta {
                start: Local
                    .with_ymd_and_hms(day.0, day.1, day.2, 18, 30, 0)
                    .unwrap(),
                name: name.into(),
                workout_id: workout.map(str::to_string),
            },
            250.0,
            &crate::store::Settings::default().hr_zones(),
            String::new(),
        );
        s.secs = min * 60.0;
        s
    }

    fn found(find: &Find) -> Vec<&'static str> {
        const NAMES: [&str; 5] = ["ramp", "alpe", "sweet", "izoard", "long"];
        let mut history = vec![
            ride("Ramp Test", Some("ramp"), (2025, 12, 9), 25.0),
            ride("Free ride", None, (2026, 10, 19), 90.0),
            ride("Sweet Spot 2×20", Some("ss"), (2026, 11, 24), 60.0),
            ride("Free ride", None, (2026, 12, 9), 45.0),
            ride("Free ride", None, (2026, 12, 19), 121.0),
        ];
        history[0].ftp_estimate = Some(251.0);
        history[1].route_id = Some("Alpe d'Huez · 13.8 km".into());
        history[3].route_id = Some("Col d'Izoard été".into());
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        find.rides(
            &history,
            today,
            |h| h.route_id.clone(),
            |id| (id == "ss").then_some("Sweet spot"),
        )
        .into_iter()
        .map(|i| NAMES[i])
        .collect()
    }

    fn search(text: &str) -> Vec<&'static str> {
        found(&Find {
            text: text.into(),
            ..Default::default()
        })
    }

    #[test]
    fn a_search_finds_names_routes_kinds_and_dates() {
        assert_eq!(search("  ").len(), 5);
        assert_eq!(search("free"), ["long", "izoard", "alpe"]);
        assert_eq!(search("d'huez"), ["alpe"]);
        assert_eq!(search("IZOARD ete"), ["izoard"]);
        assert_eq!(search("sweet spot 2x20"), ["sweet"]);
        assert_eq!(search("ftp"), ["ramp"]);
        // Every word must fit, whatever it fits.
        assert_eq!(search("free october"), ["alpe"]);
        assert_eq!(search("free ramp"), [""; 0]);
        // A day is that day, and a year may be half typed.
        assert_eq!(search("9 dec"), ["izoard", "ramp"]);
        assert_eq!(search("9 december 2026"), ["izoard"]);
        assert_eq!(search("dec 202"), ["long", "izoard", "ramp"]);
    }

    #[test]
    fn the_filters_go_by_kind_time_and_length() {
        assert!(!Find::default().on());
        let with = |kind, when, length| {
            let find = Find {
                kind,
                when,
                length,
                ..Default::default()
            };
            assert!(find.on());
            found(&find)
        };
        let (all, any) = (Kind::All, When::Any);
        assert_eq!(with(Kind::Workouts, any, Length::Any), ["sweet", "ramp"]);
        assert_eq!(
            with(Kind::Free, any, Length::Any),
            ["long", "izoard", "alpe"]
        );
        assert_eq!(with(all, When::Year(2025), Length::Any), ["ramp"]);
        // Today is the last of the days: 30 back from the 22nd is the 23rd.
        assert_eq!(
            with(all, When::Days(30), Length::Any),
            ["long", "izoard", "sweet"]
        );
        assert_eq!(with(all, any, Length::Short), ["ramp"]);
        assert_eq!(with(all, any, Length::Middle), ["izoard", "sweet", "alpe"]);
        assert_eq!(with(all, any, Length::Long), ["long"]);
        assert_eq!(with(Kind::Free, When::Days(30), Length::Middle), ["izoard"]);
    }
}
