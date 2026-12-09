//! Daily planning (FR-03.x): a few priorities for the day, a planning note,
//! optional energy, suggestions, carry-over and an end-of-day reflection.
//!
//! There's no timetable (FR-03.5) and nothing is ever marked as missed:
//! unfinished priorities are offered again the next day as "still open".

use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};

use super::tasks::{self, clean, Task};
use super::{new_id, Error, Result, Stamp};

/// The most priorities a day holds. Three is the suggestion; five the limit.
pub const MAX_PRIORITIES: usize = 5;
/// A task at most this long counts as a small step.
const SMALL_MINUTES: i64 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Energy {
    Low,
    Medium,
    High,
}

impl Energy {
    fn name(self) -> &'static str {
        match self {
            Energy::Low => "low",
            Energy::Medium => "medium",
            Energy::High => "high",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanItem {
    pub task: Task,
    /// The day it was first picked, when carried over from an earlier plan.
    pub carried_from_date: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub id: String,
    pub local_date: String,
    pub planning_note: Option<String>,
    pub reflection: Option<String>,
    pub energy: Option<Energy>,
    pub reflection_dismissed_at: Option<String>,
    pub items: Vec<PlanItem>,
}

/// Why a task is suggested, as codes the frontend turns into words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    /// Its due date has passed. Shown gently ("was due …"), never as failure.
    PastDue,
    DueToday,
    /// Due in the next three days.
    DueSoon,
    /// Already in progress.
    Started,
    HighPriority,
    /// Its project has had activity this week.
    ActiveProject,
    /// 15 minutes or less.
    Small,
    /// Interest 4 or 5.
    Interesting,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub task: Task,
    pub reasons: Vec<Reason>,
}

/// Unfinished priorities from the last planned day before today.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CarryOver {
    pub from_date: String,
    pub tasks: Vec<Task>,
}

fn valid_day(date: &str) -> Result<NaiveDate> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| Error::Invalid(format!("Not a date: {date}")))
}

fn plan_id(conn: &Connection, date: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT id FROM daily_plans WHERE local_date = ?1 AND deleted_at IS NULL",
            [date],
            |r| r.get(0),
        )
        .optional()?)
}

/// The day's plan, or `None` if it hasn't been planned.
pub fn get(conn: &Connection, date: &str) -> Result<Option<Plan>> {
    valid_day(date)?;
    let Some(id) = plan_id(conn, date)? else {
        return Ok(None);
    };
    let (planning_note, reflection, energy, reflection_dismissed_at) = conn.query_row(
        "SELECT planning_note, reflection, energy, reflection_dismissed_at
         FROM daily_plans WHERE id = ?1",
        [&id],
        |r| {
            Ok((
                r.get::<_, Option<String>>(0)?,
                r.get::<_, Option<String>>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, Option<String>>(3)?,
            ))
        },
    )?;
    let mut stmt = conn.prepare(
        "SELECT i.task_id, i.carried_from_date FROM daily_plan_items i
         JOIN tasks t ON t.id = i.task_id
         WHERE i.plan_id = ?1 AND i.deleted_at IS NULL AND t.deleted_at IS NULL
         ORDER BY i.position, i.rowid",
    )?;
    let rows = stmt
        .query_map([&id], |r| Ok((r.get::<_, String>(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, Option<String>)>>>()?;
    let mut items = Vec::new();
    for (task_id, carried_from_date) in rows {
        items.push(PlanItem {
            task: tasks::get(conn, &task_id)?,
            carried_from_date,
        });
    }
    Ok(Some(Plan {
        id,
        local_date: date.to_string(),
        planning_note,
        reflection,
        energy: energy.and_then(|e| serde_json::from_value(serde_json::Value::String(e)).ok()),
        reflection_dismissed_at,
        items,
    }))
}

/// The day's plan, created empty the first time it's touched.
fn ensure(tx: &Transaction, date: &str, stamp: &Stamp) -> Result<String> {
    valid_day(date)?;
    if let Some(id) = plan_id(tx, date)? {
        return Ok(id);
    }
    let id = new_id();
    tx.execute(
        "INSERT INTO daily_plans (id, local_date, created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, ?3, ?4)",
        params![id, date, stamp.now, stamp.device_id],
    )?;
    Ok(id)
}

fn touch_plan(
    tx: &Transaction,
    id: &str,
    set: &str,
    value: Option<&str>,
    stamp: &Stamp,
) -> Result<()> {
    tx.execute(
        &format!(
            "UPDATE daily_plans SET {set} = ?2, updated_at = ?3, device_id = ?4,
                 version = version + 1
             WHERE id = ?1"
        ),
        params![id, value, stamp.now, stamp.device_id],
    )?;
    Ok(())
}

fn saved(tx: &Transaction, date: &str) -> Result<Plan> {
    get(tx, date)?.ok_or(Error::NotFound)
}

/// Sets the day's energy, or clears it with `None`.
pub fn set_energy(
    tx: &Transaction,
    date: &str,
    energy: Option<Energy>,
    stamp: &Stamp,
) -> Result<Plan> {
    let id = ensure(tx, date, stamp)?;
    touch_plan(tx, &id, "energy", energy.map(Energy::name), stamp)?;
    saved(tx, date)
}

pub fn set_note(tx: &Transaction, date: &str, note: &str, stamp: &Stamp) -> Result<Plan> {
    let id = ensure(tx, date, stamp)?;
    touch_plan(
        tx,
        &id,
        "planning_note",
        clean(&Some(note.into())).as_deref(),
        stamp,
    )?;
    saved(tx, date)
}

pub fn set_reflection(tx: &Transaction, date: &str, text: &str, stamp: &Stamp) -> Result<Plan> {
    let id = ensure(tx, date, stamp)?;
    touch_plan(
        tx,
        &id,
        "reflection",
        clean(&Some(text.into())).as_deref(),
        stamp,
    )?;
    saved(tx, date)
}

/// "Not today" on the reflection prompt: not offered again for this day.
pub fn dismiss_reflection(tx: &Transaction, date: &str, stamp: &Stamp) -> Result<Plan> {
    let id = ensure(tx, date, stamp)?;
    touch_plan(tx, &id, "reflection_dismissed_at", Some(&stamp.now), stamp)?;
    saved(tx, date)
}

/// Adds a task to the day's priorities, at the end.
pub fn add(
    tx: &Transaction,
    date: &str,
    task_id: &str,
    carried_from_date: Option<&str>,
    stamp: &Stamp,
) -> Result<Plan> {
    let task = tasks::get(tx, task_id)?;
    let id = ensure(tx, date, stamp)?;
    let plan = saved(tx, date)?;
    if plan.items.iter().any(|i| i.task.id == task.id) {
        return Ok(plan);
    }
    if plan.items.len() >= MAX_PRIORITIES {
        return Err(Error::Invalid(format!(
            "A day holds up to {MAX_PRIORITIES} priorities. Swap one out to add this."
        )));
    }
    if let Some(from) = carried_from_date {
        valid_day(from)?;
    }
    tx.execute(
        "INSERT INTO daily_plan_items (id, plan_id, task_id, position, carried_from_date,
             created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, ?7)",
        params![
            new_id(),
            id,
            task.id,
            plan.items.len() as i64,
            carried_from_date,
            stamp.now,
            stamp.device_id
        ],
    )?;
    saved(tx, date)
}

pub fn remove(tx: &Transaction, date: &str, task_id: &str, stamp: &Stamp) -> Result<Plan> {
    let Some(id) = plan_id(tx, date)? else {
        return Err(Error::NotFound);
    };
    tx.execute(
        "UPDATE daily_plan_items SET deleted_at = ?3, updated_at = ?3, device_id = ?4,
             version = version + 1
         WHERE plan_id = ?1 AND task_id = ?2 AND deleted_at IS NULL",
        params![id, task_id, stamp.now, stamp.device_id],
    )?;
    saved(tx, date)
}

/// Puts the priorities in the given order. Tasks not listed keep their place
/// after the listed ones.
pub fn reorder(tx: &Transaction, date: &str, task_ids: &[String], stamp: &Stamp) -> Result<Plan> {
    let Some(id) = plan_id(tx, date)? else {
        return Err(Error::NotFound);
    };
    let plan = saved(tx, date)?;
    let mut order: Vec<&str> = task_ids.iter().map(String::as_str).collect();
    for item in &plan.items {
        if !order.contains(&item.task.id.as_str()) {
            order.push(&item.task.id);
        }
    }
    for (position, task_id) in order.iter().enumerate() {
        tx.execute(
            "UPDATE daily_plan_items SET position = ?3, updated_at = ?4, device_id = ?5,
                 version = version + 1
             WHERE plan_id = ?1 AND task_id = ?2 AND deleted_at IS NULL AND position != ?3",
            params![id, task_id, position as i64, stamp.now, stamp.device_id],
        )?;
    }
    saved(tx, date)
}

fn is_open(task: &Task) -> bool {
    task.status != "done" && task.archived_at.is_none()
}

/// Priorities from the last planned day before `date` that are still open and
/// not already planned for `date`.
pub fn carry_over(conn: &Connection, date: &str) -> Result<Option<CarryOver>> {
    valid_day(date)?;
    let today: Vec<String> = get(conn, date)?
        .map(|p| p.items.into_iter().map(|i| i.task.id).collect())
        .unwrap_or_default();
    let mut stmt = conn.prepare(
        "SELECT DISTINCT p.local_date FROM daily_plans p
         JOIN daily_plan_items i ON i.plan_id = p.id AND i.deleted_at IS NULL
         WHERE p.local_date < ?1 AND p.deleted_at IS NULL
         ORDER BY p.local_date DESC LIMIT 1",
    )?;
    let Some(from_date) = stmt
        .query_row([date], |r| r.get::<_, String>(0))
        .optional()?
    else {
        return Ok(None);
    };
    let earlier = get(conn, &from_date)?.map(|p| p.items).unwrap_or_default();
    let tasks: Vec<Task> = earlier
        .into_iter()
        .map(|i| i.task)
        .filter(|t| is_open(t) && !today.contains(&t.id))
        .collect();
    Ok((!tasks.is_empty()).then_some(CarryOver { from_date, tasks }))
}

/// Ranks open tasks for the day (FR-03.2): due dates first, then tasks already
/// started, priority, active projects, and, when given, energy and interest.
/// On a low-energy day only small steps are suggested: an estimate of 15
/// minutes or less, or a written next action (FR-03.6).
pub fn suggest(
    conn: &Connection,
    date: &str,
    energy: Option<Energy>,
    limit: usize,
) -> Result<Vec<Suggestion>> {
    let day = valid_day(date)?;
    let soon = (day + chrono::Days::new(3)).format("%Y-%m-%d").to_string();
    let week_ago = (day - chrono::Days::new(7)).format("%Y-%m-%d").to_string();
    let planned: Vec<String> = get(conn, date)?
        .map(|p| p.items.into_iter().map(|i| i.task.id).collect())
        .unwrap_or_default();

    // Projects with a task touched this week.
    let mut stmt = conn.prepare(
        "SELECT DISTINCT t.project_id FROM tasks t JOIN projects p ON p.id = t.project_id
         WHERE t.deleted_at IS NULL AND p.deleted_at IS NULL AND p.archived_at IS NULL
             AND p.status = 'active' AND t.updated_at >= ?1",
    )?;
    let active: Vec<String> = stmt
        .query_map([&week_ago], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;

    let mut scored = Vec::new();
    for task in tasks::list(conn, tasks::View::Today, date)?
        .into_iter()
        .chain(tasks::list(conn, tasks::View::Backlog, date)?)
        .chain(tasks::list(conn, tasks::View::Upcoming, date)?)
    {
        // Deferred to a later day: not today's business.
        if planned.contains(&task.id) || task.deferred_until.as_deref().is_some_and(|d| d > date) {
            continue;
        }
        let small = task.estimated_minutes.is_some_and(|m| m <= SMALL_MINUTES);
        if energy == Some(Energy::Low) && !small && task.next_action.is_none() {
            continue;
        }
        let mut score = 0i64;
        let mut reasons = Vec::new();
        match task.due_date.as_deref() {
            Some(d) if d < date => {
                score += 40;
                reasons.push(Reason::PastDue);
            }
            Some(d) if d == date => {
                score += 40;
                reasons.push(Reason::DueToday);
            }
            Some(d) if d <= soon.as_str() => {
                score += 20;
                reasons.push(Reason::DueSoon);
            }
            _ => {}
        }
        if task.status == "doing" {
            score += 25;
            reasons.push(Reason::Started);
        }
        match task.priority.as_deref() {
            Some("high") => {
                score += if energy == Some(Energy::High) { 25 } else { 15 };
                reasons.push(Reason::HighPriority);
            }
            Some("medium") => score += 5,
            Some("low") => score -= 5,
            _ => {}
        }
        if task.project_id.as_ref().is_some_and(|p| active.contains(p)) {
            score += 10;
            reasons.push(Reason::ActiveProject);
        }
        if small {
            score += if energy == Some(Energy::Low) { 20 } else { 5 };
            reasons.push(Reason::Small);
        }
        if let Some(interest) = task.interest_level {
            let weight = if energy == Some(Energy::Low) { 6 } else { 3 };
            score += (interest - 3) * weight;
            if interest >= 4 {
                reasons.push(Reason::Interesting);
            }
        }
        scored.push((score, task.created_at.clone(), Suggestion { task, reasons }));
    }
    // Highest score first; older tasks first among equals.
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Ok(scored.into_iter().take(limit).map(|(_, _, s)| s).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tasks::TaskInput;
    use crate::db::Db;

    const DAY: &str = "2026-12-09";
    const YESTERDAY: &str = "2026-12-08";

    fn task(db: &Db, input: TaskInput) -> String {
        db.write(|tx, s| tasks::create(tx, &input, s)).unwrap().id
    }

    fn titled(title: &str) -> TaskInput {
        TaskInput {
            title: title.into(),
            ..Default::default()
        }
    }

    fn titles(s: &[Suggestion]) -> Vec<&str> {
        s.iter().map(|s| s.task.title.as_str()).collect()
    }

    #[test]
    fn a_plan_is_created_when_first_touched() {
        let db = Db::open_in_memory().unwrap();
        assert!(db.with(|c| get(c, DAY)).unwrap().is_none());
        let plan = db
            .write(|tx, s| set_note(tx, DAY, "  Keep it light  ", s))
            .unwrap();
        assert_eq!(plan.planning_note.as_deref(), Some("Keep it light"));
        let plan = db
            .write(|tx, s| set_energy(tx, DAY, Some(Energy::Low), s))
            .unwrap();
        assert_eq!(plan.energy, Some(Energy::Low));
        assert_eq!(plan.planning_note.as_deref(), Some("Keep it light"));
        assert!(db.write(|tx, s| set_note(tx, "today", "x", s)).is_err());
    }

    #[test]
    fn priorities_are_ordered_capped_and_join_today() {
        let db = Db::open_in_memory().unwrap();
        let ids: Vec<String> = (1..=6)
            .map(|i| task(&db, titled(&format!("T{i}"))))
            .collect();
        for id in &ids[..5] {
            db.write(|tx, s| add(tx, DAY, id, None, s)).unwrap();
        }
        // Adding twice is harmless; a sixth is refused kindly.
        db.write(|tx, s| add(tx, DAY, &ids[0], None, s)).unwrap();
        let err = db
            .write(|tx, s| add(tx, DAY, &ids[5], None, s))
            .unwrap_err();
        assert!(err.contains("up to 5"), "{err}");

        let plan = db
            .write(|tx, s| reorder(tx, DAY, &[ids[2].clone(), ids[0].clone()], s))
            .unwrap();
        let order: Vec<&str> = plan.items.iter().map(|i| i.task.title.as_str()).collect();
        assert_eq!(order, ["T3", "T1", "T2", "T4", "T5"]);

        // Chosen priorities show in Today even without a due date.
        let today = db
            .with(|c| tasks::list(c, tasks::View::Today, DAY))
            .unwrap();
        assert_eq!(today.len(), 5);
        let backlog = db
            .with(|c| tasks::list(c, tasks::View::Backlog, DAY))
            .unwrap();
        assert_eq!(backlog.len(), 1);

        let plan = db.write(|tx, s| remove(tx, DAY, &ids[2], s)).unwrap();
        assert_eq!(plan.items.len(), 4);
    }

    #[test]
    fn unfinished_priorities_carry_over_without_judgement() {
        let db = Db::open_in_memory().unwrap();
        let done = task(&db, titled("Done yesterday"));
        let open = task(&db, titled("Still open"));
        let moved = task(&db, titled("Already moved"));
        for id in [&done, &open, &moved] {
            db.write(|tx, s| add(tx, "2026-12-07", id, None, s))
                .unwrap();
        }
        db.write(|tx, s| tasks::set_status(tx, &done, "done", s))
            .unwrap();
        db.write(|tx, s| add(tx, DAY, &moved, Some("2026-12-07"), s))
            .unwrap();

        // The last planned day was the 7th; the 8th had no plan.
        let carry = db.with(|c| carry_over(c, DAY)).unwrap().unwrap();
        assert_eq!(carry.from_date, "2026-12-07");
        let names: Vec<&str> = carry.tasks.iter().map(|t| t.title.as_str()).collect();
        assert_eq!(names, ["Still open"]);

        let plan = db.with(|c| get(c, DAY)).unwrap().unwrap();
        assert_eq!(
            plan.items[0].carried_from_date.as_deref(),
            Some("2026-12-07")
        );
        assert!(db.with(|c| carry_over(c, "2026-12-07")).unwrap().is_none());
    }

    #[test]
    fn suggestions_rank_due_dates_and_started_work_first() {
        let db = Db::open_in_memory().unwrap();
        task(&db, titled("Someday"));
        task(
            &db,
            TaskInput {
                due_date: Some(YESTERDAY.into()),
                ..titled("Was due")
            },
        );
        task(
            &db,
            TaskInput {
                priority: Some("high".into()),
                ..titled("Important")
            },
        );
        let started = task(&db, titled("Started"));
        db.write(|tx, s| tasks::set_status(tx, &started, "doing", s))
            .unwrap();
        task(
            &db,
            TaskInput {
                due_date: Some("2026-12-30".into()),
                ..titled("Far off")
            },
        );
        let deferred = task(&db, titled("Deferred"));
        db.write(|tx, s| tasks::defer(tx, &deferred, Some("2026-12-20".into()), s))
            .unwrap();

        let s = db.with(|c| suggest(c, DAY, None, 10)).unwrap();
        assert_eq!(
            titles(&s),
            ["Was due", "Started", "Important", "Someday", "Far off"]
        );
        assert_eq!(s[0].reasons, [Reason::PastDue]);

        // Planned tasks aren't suggested again.
        db.write(|tx, st| add(tx, DAY, &started, None, st)).unwrap();
        let s = db.with(|c| suggest(c, DAY, None, 2)).unwrap();
        assert_eq!(titles(&s), ["Was due", "Important"]);
    }

    #[test]
    fn low_energy_suggests_only_small_steps() {
        let db = Db::open_in_memory().unwrap();
        task(
            &db,
            TaskInput {
                priority: Some("high".into()),
                estimated_minutes: Some(120),
                ..titled("Big report")
            },
        );
        task(
            &db,
            TaskInput {
                estimated_minutes: Some(10),
                ..titled("Reply to Sam")
            },
        );
        task(
            &db,
            TaskInput {
                next_action: Some("Open the file".into()),
                interest_level: Some(5),
                ..titled("Tidy notes")
            },
        );
        let all = db.with(|c| suggest(c, DAY, None, 10)).unwrap();
        assert_eq!(all.len(), 3);
        let low = db.with(|c| suggest(c, DAY, Some(Energy::Low), 10)).unwrap();
        assert_eq!(titles(&low), ["Reply to Sam", "Tidy notes"]);
        assert!(low[0].reasons.contains(&Reason::Small));
        assert!(low[1].reasons.contains(&Reason::Interesting));
    }

    #[test]
    fn reflection_is_saved_or_dismissed_for_the_day() {
        let db = Db::open_in_memory().unwrap();
        let plan = db
            .write(|tx, s| set_reflection(tx, DAY, "Good enough day", s))
            .unwrap();
        assert_eq!(plan.reflection.as_deref(), Some("Good enough day"));
        let plan = db
            .write(|tx, s| dismiss_reflection(tx, YESTERDAY, s))
            .unwrap();
        assert!(plan.reflection_dismissed_at.is_some());
        let hits = db
            .with(|c| crate::db::search::search(c, "enough", 5))
            .unwrap();
        assert_eq!(hits[0].entity, "plan");
        assert_eq!(hits[0].title, DAY);
    }
}
