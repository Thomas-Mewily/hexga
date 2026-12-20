//! The text formats of what a profiler recorded.
use super::*;
use std::fmt::Write;

/// The page of [`ProfilerExport::to_timeline_html`]: `/*PROFILER_DATA*/` is replaced by [`ProfilerExport::to_timeline_json`].
const TIMELINE_HTML: &str = include_str!("timeline.html");

/// What a profiler recorded, as text. Implemented for [`ProfilerZones`] and the [`Profiler`] singleton.
///
/// Each export of the singleton reads its own copy of the samples: export a [`Profiler::snapshot`] to get several formats
/// of the same ones.
pub trait ProfilerExport {
    /// Traverses a copy of all recorded paths depth-first, with siblings sorted by name: what is exported.
    fn traverse(&self) -> ZoneTraversal;
    /// Named boundaries in chronological order.
    fn separators(&self) -> Vec<Separator>;
    /// Log and allocation events in chronological order.
    fn events(&self) -> Vec<TimelineEvent>;

    /// The raw samples as tab-separated values: one row per sample, from the oldest to the newest for each zone.
    /// Times in seconds since the app started.
    ///
    /// The `\`, the tabs and the line breaks of a zone name are escaped with a `\`.
    fn to_tsv(&self) -> String {
        self.to_tsv_between(None, None)
    }

    /// [`Self::to_tsv`], only the samples between `begin` and `end` (`None`: no limit), in seconds since the app started: a
    /// sample is there if a part of it is. The valid times: [`Self::time_range`].
    fn to_tsv_between(&self, begin: Option<Duration>, end: Option<Duration>) -> String {
        table(self.traverse(), '\t', between(begin, end), |name| name.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n").replace('\r', "\\r"))
    }

    /// The rows of [`Self::to_tsv`] as comma-separated values. A zone name is quoted if needed (see RFC 4180).
    fn to_csv(&self) -> String {
        self.to_csv_between(None, None)
    }

    /// [`Self::to_csv`], only the samples between `begin` and `end` (see [`Self::to_tsv_between`]).
    fn to_csv_between(&self, begin: Option<Duration>, end: Option<Duration>) -> String {
        table(self.traverse(), ',', between(begin, end), |name| match name.chars().any(|c| matches!(c, ',' | '"' | '\n' | '\r')) {
            true => format!("\"{}\"", name.replace('"', "\"\"")),
            false => name,
        })
    }

    /// The first and the last times of everything recorded (zones, separators and events), in seconds since the app started:
    /// what the `_between` exports can have. `None` when nothing is recorded.
    fn time_range(&self) -> Option<(Duration, Duration)> {
        let zones = self.traverse().flat_map(|(_, history)| history.iter().map(|zone| (zone.begin, zone.end)).collect::<Vec<_>>());
        let separators = self.separators().into_iter().map(|separator| (separator.time, separator.time));
        let events = self.events().into_iter().map(|event| (event.time, event.end.unwrap_or(event.time)));
        zones.chain(separators).chain(events).fold(None, |range, (from, to)| match range {
            None => Some((from, to)),
            Some((start, stop)) => Some((if from < start { from } else { start }, if to > stop { to } else { stop })),
        })
    }

    /// A page showing the samples on a timeline, with a summary of each zone, to open in a browser.
    /// The data is embedded: it works offline.
    ///
    /// The page can show new samples without being reloaded: its `hexga_profiler_update(json)` takes a
    /// [`Self::to_timeline_json`] (a live view of an app, like the profiler of the examples on the website).
    fn to_timeline_html(&self) -> String {
        TIMELINE_HTML.replace("/*PROFILER_DATA*/", &self.to_timeline_json())
    }

    /// The data of [`Self::to_timeline_html`], as JSON: to update a timeline page already open (see there).
    fn to_timeline_json(&self) -> String {
        self.to_timeline_json_between(None, None)
    }

    /// [`Self::to_timeline_html`], only what is between `begin` and `end` (see [`Self::to_timeline_json_between`]).
    fn to_timeline_html_between(&self, begin: Option<Duration>, end: Option<Duration>) -> String {
        TIMELINE_HTML.replace("/*PROFILER_DATA*/", &self.to_timeline_json_between(begin, end))
    }

    /// [`Self::to_timeline_json`], only what is between `begin` and `end` (`None`: no limit), in seconds since the app
    /// started: a live timeline asks for what it shows, not for everything. A zone is there if a part of it is.
    ///
    /// `start` and `stop` are the first and last times of everything recorded, not only of what is between, and
    /// `lastSeparators` the last separator of each name.
    fn to_timeline_json_between(&self, begin: Option<Duration>, end: Option<Duration>) -> String {
        let inside = |from: Duration, to: Duration| begin.is_none_or(|begin| to >= begin) && end.is_none_or(|end| from <= end);
        let (mut start, mut stop) = (None::<Duration>, None::<Duration>);
        let mut extend = |from: Duration, to: Duration| {
            start = Some(start.map_or(from, |start| if from < start { from } else { start }));
            stop = Some(stop.map_or(to, |stop| if to > stop { to } else { stop }));
        };
        let zones = self.traverse().collect::<Vec<_>>();
        // `{"paths":[{"name":"event/draw","depth":1,"since":null,"maxAge":10}],"zones":[[path, begin, end]]}`, in seconds.
        // `since`: only set when the history is full, its older samples were then dropped.
        let mut data = String::from("{\"paths\":[");
        for (index, (path, history)) in zones.iter().enumerate() {
            if index != 0 {
                data.push(',');
            }
            data.push_str("{\"name\":");
            json_string(&mut data, &path.to_string());
            let seconds = |time: Option<Duration>| time.map_or_else(|| String::from("null"), |time| time.secs().to_string());
            let since = history.iter().next().filter(|_| history.len() >= history.max_history()).map(|zone| zone.begin);
            let _ = write!(data, ",\"depth\":{},\"since\":{},\"maxAge\":{}}}", path.len().saturating_sub(1), seconds(since), seconds(history.max_age()));
        }
        data.push_str("],\"zones\":[");
        let mut first = true;
        for (index, (_, history)) in zones.iter().enumerate() {
            for zone in history {
                extend(zone.begin, zone.end);
                if !inside(zone.begin, zone.end) {
                    continue;
                }
                if !first {
                    data.push(',');
                }
                first = false;
                let _ = write!(data, "[{index},{},{},", zone.begin.secs(), zone.end.secs());
                match zone.location {
                    Some((file, line)) => {
                        json_string(&mut data, &format!("{file}:{line}"));
                    }
                    None => data.push_str("null"),
                }
                data.push(']');
            }
        }
        data.push_str("],\"separators\":[");
        let all_separators = self.separators();
        all_separators.iter().for_each(|separator| extend(separator.time, separator.time));
        let separators = all_separators.iter().filter(|separator| inside(separator.time, separator.time));
        for (index, separator) in separators.enumerate() {
            if index != 0 { data.push(','); }
            data.push('[');
            json_string(&mut data, &separator.name);
            let _ = write!(data, ",{}]", separator.time.secs());
        }
        // Of everything recorded: the part given can have none.
        let mut last_separators: Vec<&Separator> = Vec::new();
        for separator in &all_separators {
            match last_separators.iter_mut().find(|last| last.name == separator.name) {
                Some(last) => *last = separator,
                None => last_separators.push(separator),
            }
        }
        data.push_str("],\"lastSeparators\":[");
        for (index, separator) in last_separators.iter().enumerate() {
            if index != 0 { data.push(','); }
            data.push('[');
            json_string(&mut data, &separator.name);
            let _ = write!(data, ",{}]", separator.time.secs());
        }
        data.push_str("],\"events\":[");
        // The zones and the separators are also events of the profiler: they are already above.
        let events = self.events();
        let events = events.iter().filter(|event| !matches!(event.kind, "zone" | "separator"));
        events.clone().for_each(|event| extend(event.time, event.end.unwrap_or(event.time)));
        let events = events.filter(|event| inside(event.time, event.end.unwrap_or(event.time)));
        for (index, event) in events.enumerate() {
            if index != 0 { data.push(','); }
            data.push('[');
            json_string(&mut data, event.kind);
            data.push(',');
            json_string(&mut data, &event.text);
            let _ = write!(data, ",{},", event.time.secs());
            match event.end {
                Some(end) => { let _ = write!(data, "{}", end.secs()); }
                None => data.push_str("null"),
            }
            data.push(',');
            match event.location {
                Some((file, line)) => json_string(&mut data, &format!("{file}:{line}")),
                None => data.push_str("null"),
            }
            data.push(']');
        }
        let seconds = |time: Option<Duration>| time.map_or_else(|| String::from("null"), |time| time.secs().to_string());
        let _ = write!(data, "],\"start\":{},\"stop\":{}}}", seconds(start), seconds(stop));
        data
    }
}

impl ProfilerExport for ProfilerZones {
    fn traverse(&self) -> ZoneTraversal {
        ZoneTraversal::new(self)
    }
    fn separators(&self) -> Vec<Separator> { self.separators() }
    fn events(&self) -> Vec<TimelineEvent> { self.events() }
}

impl ProfilerExport for Profiler {
    fn traverse(&self) -> ZoneTraversal {
        // Locked only to copy the samples, not while they are formatted.
        PROFILER.get_mut().traverse()
    }
    fn separators(&self) -> Vec<Separator> { self.snapshot().separators() }
    fn events(&self) -> Vec<TimelineEvent> { self.snapshot().events() }
}

/// Whether a sample from `from` to `to` is (partly) between `begin` and `end`.
fn between(begin: Option<Duration>, end: Option<Duration>) -> impl Fn(&Zone) -> bool {
    move |zone| begin.is_none_or(|begin| zone.end >= begin) && end.is_none_or(|end| zone.begin <= end)
}

/// One row per sample `inside`, after a header. `field` makes the name of a zone fit in one field.
fn table(zones: ZoneTraversal, separator: char, inside: impl Fn(&Zone) -> bool, field: impl Fn(String) -> String) -> String {
    let s = separator;
    let mut output = format!("zone{s}max_history{s}max_age_s{s}sample{s}begin_s{s}end_s{s}duration_s\n");
    for (path, history) in zones {
        let name = field(path.to_string());
        let max_history = history.max_history();
        let max_age = history.max_age().map(|age| age.secs().to_string()).unwrap_or_default();
        if history.is_empty() {
            let _ = writeln!(output, "{name}{s}{max_history}{s}{max_age}{s}{s}{s}{s}");
        }
        for (index, zone) in history.iter().enumerate().filter(|(_, zone)| inside(zone)) {
            let (begin, end, duration) = (zone.begin.secs(), zone.end.secs(), zone.duration().secs());
            let _ = writeln!(output, "{name}{s}{max_history}{s}{max_age}{s}{index}{s}{begin}{s}{end}{s}{duration}");
        }
    }
    output
}

/// A JSON string, also safe inside a `<script>` (no `<`).
fn json_string(output: &mut String, text: &str) {
    output.push('"');
    for c in text.chars() {
        match c {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '<' => output.push_str("\\u003c"),
            c if (c as u32) < 0x20 => {
                let _ = write!(output, "\\u{:04x}", c as u32);
            }
            c => output.push(c),
        }
    }
    output.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_quotes_the_names_which_need_it() {
        let profiler = ProfilerZones::default();
        let mut scopes = &profiler;
        scopes.scope_fn_with(ZoneName::Borrowed(r#"a,"b""#), |_| {});

        assert!(str::contains(&profiler.to_csv(), "\n\"a,\"\"b\"\"\",1,,0,"));
        assert!(str::contains(&profiler.to_tsv(), "\na,\"b\"\t1\t\t0\t"));
    }

    #[test]
    fn exports_a_timeline_and_the_raw_samples() {
        let profiler = ProfilerZones::with_max_history(2);
        profiler.separator("frame");
        profiler.event("log", "ready");
        let mut scopes = &profiler;
        for _ in 0..2 {
            scopes.scope_fn_with(ZoneName::Borrowed("frame/draw<script>"), |_| {});
        }

        let samples = profiler.to_tsv();
        assert!(samples.starts_with("zone\tmax_history\tmax_age_s\tsample\tbegin_s\tend_s\tduration_s\n"));
        let draws = samples.lines().filter(|line| line.starts_with("frame/draw<script>\t2\t\t")).collect::<Vec<_>>();
        assert_eq!(draws.len(), 2);
        assert!(draws[0].starts_with("frame/draw<script>\t2\t\t0\t") && draws[1].starts_with("frame/draw<script>\t2\t\t1\t"));

        let csv = profiler.to_csv();
        assert_eq!(csv, samples.replace('\t', ","));

        let html = profiler.to_timeline_html();
        assert!(!str::contains(&html, "/*PROFILER_DATA*/"));
        // The name can't end the script early.
        assert!(str::contains(&html, r#"{"name":"frame/draw\u003cscript>","depth":1,"since":"#));
        assert!(str::contains(&html, "\"separators\":[[\"frame\","));
        assert!(str::contains(&html, "[\"log\",\"ready\","));
        // Once, in the zones: not again in the events.
        assert!(!str::contains(&html, "[\"zone\","));
        assert!(!str::contains(&html, "[\"separator\","));
        assert_eq!(html.matches("<script>").count(), 1);
        assert!(str::contains(&html, &profiler.to_timeline_json()));

        // Between: only the zones there, and still the bounds of everything.
        let json = profiler.to_timeline_json_between(Some(Duration::from_secs(1e9)), None);
        assert!(str::contains(&json, "\"zones\":[],\"separators\":[],\"lastSeparators\":[[\"frame\","));
        assert!(!str::contains(&json, "\"stop\":null"));
        assert!(str::contains(&profiler.to_timeline_html_between(Some(Duration::from_secs(1e9)), None), &json));
        // The rows of the samples between only.
        assert_eq!(profiler.to_tsv_between(Some(Duration::from_secs(1e9)), None), "zone\tmax_history\tmax_age_s\tsample\tbegin_s\tend_s\tduration_s\n");
        let (start, stop) = profiler.time_range().expect("something is recorded");
        assert!(start <= stop);
        assert_eq!(profiler.to_tsv_between(Some(start), Some(stop)), profiler.to_tsv());
        assert_eq!(ProfilerZones::default().time_range(), None);
    }
}
