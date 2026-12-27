use super::*;
use std::cell::Cell;
#[derive(Clone, Copy, Default)]
pub struct Plan {
    pub choice: usize,
    scheme: [u32; 4],
    old: Values,
}
thread_local! {static PLAN:Cell<Plan>=Cell::new(Plan::default());static ON:Cell<bool>=const{Cell::new(false)};}
pub fn get() -> Plan {
    PLAN.get()
}
pub fn set(p: Plan) {
    PLAN.set(p)
}
impl Plan {
    pub fn encode(self) -> String {
        let [a, b, c, d] = self.scheme;
        let [x, y, z] = self.old;
        format!("{} {a} {b} {c} {d} {x} {y} {z}", self.choice)
    }
    pub fn load(s: &str) -> Self {
        let v = s
            .split_whitespace()
            .skip(18)
            .take(8)
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_default();
        if let [n, a, b, c, d, x, y, z] = v[..] {
            if n <= 4 && z <= 6 && [a, b, c, d] != [0; 4] {
                return Self {
                    choice: n as usize,
                    scheme: [a, b, c, d],
                    old: [x, y, z],
                };
            }
        }
        Self::default()
    }
}
pub fn cable_enabled(s: &str) -> bool {
    s.split_whitespace().nth(26) != Some("0")
}
unsafe fn active() -> Result<GUID, String> {
    let mut p = nil();
    check(PowerGetActiveScheme(nil(), &mut p))?;
    let g = *p;
    LocalFree(p.cast());
    Ok(g)
}
unsafe fn read_dc(g: &GUID) -> Result<Values, String> {
    let mut v = [0; 3];
    for i in 0..3 {
        let err = PowerReadDCValueIndex(nil(), g, &CPU, &KEYS[i], &mut v[i]);
        if i == 1 && matches!(err, 2 | 50 | 1168) {
            v[i] = v[0]
        } else {
            check(err)?
        }
    }
    Ok(v)
}
unsafe fn write_dc(g: &GUID, v: Values) -> Result<(), String> {
    for i in 0..3 {
        let mut n = 0;
        if i == 1
            && matches!(
                PowerReadDCValueIndex(nil(), g, &CPU, &KEYS[i], &mut n),
                2 | 50 | 1168
            )
        {
            continue;
        }
        check(PowerWriteDCValueIndex(nil(), g, &CPU, &KEYS[i], v[i]))?
    }
    let id: [u32; 4] = std::mem::transmute(active()?);
    if id == std::mem::transmute::<GUID, [u32; 4]>(*g) {
        check(PowerSetActiveScheme(nil(), g))?
    }
    if read_dc(g)? != v {
        return Err(crate::lang::pick(
            "Windows не сохранила параметры батареи.",
            "Windows could not save the battery settings.",
        )
        .into());
    }
    Ok(())
}
thread_local! {static MANUAL:Cell<usize>=const{Cell::new(4)};}
pub unsafe fn dc() -> bool {
    let mut status = zeroed();
    GetSystemPowerStatus(&mut status) != 0 && status.ACLineStatus == 0
}
fn io(e: std::io::Error) -> String {
    local_format!("Файл исходных лимитов: {e}", "Original limits file: {e}")
}
fn baseline(g: GUID, now: [Values; 2], create: bool) -> Result<[Values; 2], String> {
    let id: [u32; 4] = unsafe { std::mem::transmute(g) };
    let path = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(
        format!(
            "QModePublic-{:08x}{:08x}{:08x}{:08x}.limits",
            id[0], id[1], id[2], id[3]
        ),
    );
    match std::fs::read_to_string(&path) {
        Ok(s) => {
            let v = s
                .split_whitespace()
                .map(str::parse::<u32>)
                .collect::<Result<Vec<_>, _>>()
                .unwrap_or_default();
            if let [a, b, c, d] = v[..] {
                Ok([[a, b, 0], [c, d, 0]])
            } else {
                Err(crate::lang::pick(
                    "Повреждён файл исходных лимитов.",
                    "The original limits file is damaged.",
                )
                .into())
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut v = now;
            let legacy = get();
            if legacy.choice != 0 && legacy.scheme == id {
                v[1] = legacy.old
            }
            if create {
                let tmp = path.with_extension("limits.tmp");
                std::fs::write(
                    &tmp,
                    format!("{} {} {} {}", v[0][0], v[0][1], v[1][0], v[1][1]),
                )
                .and_then(|_| std::fs::rename(tmp, path))
                .map_err(io)?
            }
            Ok(v)
        }
        Err(e) => Err(io(e)),
    }
}
struct State {
    g: GUID,
    now: [Values; 2],
    base: [Values; 2],
}
impl State {
    unsafe fn load(create: bool) -> Result<Self, String> {
        let g = active()?;
        let now = [read(&g)?, read_dc(&g)?];
        Ok(Self {
            g,
            now,
            base: baseline(g, now, create)?,
        })
    }
    fn index(&self, dc: bool) -> usize {
        if dc {
            return current_choice().unwrap_or(4);
        }
        identify(presets(), self.now[0], self.base[0], modes::last())
    }
    unsafe fn commit(
        &self,
        next: [Values; 2],
        store: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let ac = next[0] != self.now[0];
        let dc = next[1] != self.now[1];
        let result = (|| {
            if ac {
                write(&self.g, next[0])?
            }
            if dc {
                write_dc(&self.g, next[1])?
            }
            store()
        })();
        if let Err(e) = result {
            let a = !ac || write(&self.g, self.now[0]).is_ok();
            let b = !dc || write_dc(&self.g, self.now[1]).is_ok();
            if !a || !b {
                return Err(local_format!(
                    "{e} Проверьте схему питания Windows.",
                    "{e} Check your Windows power plan."
                ));
            }
            return Err(e);
        }
        Ok(())
    }
}
pub fn current_choice() -> Option<usize> {
    let n = get().choice;
    if n == 0 {
        return None;
    }
    let m = MANUAL.get();
    Some(if m < 4 { m } else { n - 1 })
}
pub unsafe fn ac_index() -> usize {
    State::load(false).map(|s| s.index(false)).unwrap_or(3)
}
pub unsafe fn power(action: usize) -> Result<usize, String> {
    let on = dc();
    let n = get().choice;
    if on && n == 0 {
        return Ok(4);
    }
    let s = State::load(action != 4)?;
    let n = if get().scheme == std::mem::transmute::<GUID, [u32; 4]>(s.g) {
        n
    } else {
        0
    };
    if on && n == 0 {
        return Ok(4);
    }
    let idx = s.index(on);
    if action == 4 {
        return Ok(idx);
    }
    let i = match action {
        3 => cycle(on, n, idx).unwrap(),
        5 if on => 3,
        0..=2 => action,
        _ => return Ok(idx),
    };
    let next = route(s.now, s.base, presets(), n, on, i);
    s.commit(next, || Ok(()))?;
    if on {
        MANUAL.set(i)
    } else {
        select(i)
    }
    Ok(i)
}
pub unsafe fn save(
    n: usize,
    p: Presets,
    store: impl FnOnce(Plan) -> Result<(), String>,
) -> Result<(), String> {
    if n == get().choice && p == presets() {
        return store(get());
    }
    let prev = get();
    // Disabling battery control must not depend on AC data or activate another plan.
    if n == 0 && prev.choice != 0 && p == presets() {
        let g: GUID = std::mem::transmute(prev.scheme);
        let before = read_dc(&g)?;
        let off = Plan::default();
        let result = (|| {
            if before != prev.old {
                write_dc(&g, prev.old)?;
            }
            store(off)
        })();
        if let Err(e) = result {
            if before != prev.old && write_dc(&g, before).is_err() {
                return Err(local_format!(
                    "{e} Проверьте параметры батареи в Windows.",
                    "{e} Check your battery settings in Windows."
                ));
            }
            return Err(e);
        }
        set(off);
        MANUAL.set(4);
        return Ok(());
    }
    let s = State::load(true)?;
    let idx = s.index(false);
    let (plan, mut next) = saved_values(
        prev,
        n,
        p,
        presets(),
        idx,
        s.now,
        s.base,
        std::mem::transmute(s.g),
    )?;
    let keep_manual = n != 0 && n == prev.choice && MANUAL.get() < 4 && dc();
    if keep_manual {
        next[1] = if MANUAL.get() == 3 {
            next[0]
        } else {
            resolve(p, s.base[1], MANUAL.get())
        };
    }
    s.commit(next, || store(plan))?;
    set(plan);
    select(idx);
    if !keep_manual {
        MANUAL.set(4);
    }
    Ok(())
}
pub unsafe fn rearm() -> Result<(), String> {
    let plan = get();
    let n = plan.choice;
    if n > 0 {
        let s = State::load(true)?;
        if plan.scheme != [0; 4] && plan.scheme != std::mem::transmute::<GUID, [u32; 4]>(s.g) {
            return Ok(());
        }
        let mut next = s.now;
        next[1] = if n == 4 {
            next[0]
        } else {
            resolve(presets(), s.base[1], n - 1)
        };
        s.commit(next, || Ok(()))?;
    }
    MANUAL.set(4);
    Ok(())
}
pub unsafe fn changed(h: HWND, notify: bool) {
    let on = dc();
    let changed = ON.replace(on) != on;
    if changed || !notify {
        if let Err(e) = rearm() {
            alert(&e)
        }
    }
    if changed && notify {
        let i = power(4).unwrap_or(4);
        tray(h, NIM_MODIFY, i, "");
        if !settings::cable() {
            return;
        }
        if i < 3 {
            overlay::show(i + if on { 6 } else { 3 })
        } else if i == 3 && on {
            overlay::show(9 + ac_index())
        } else {
            overlay::show(if on { 13 } else { 14 })
        }
    }
}
fn saved_values(
    prev: Plan,
    n: usize,
    p: Presets,
    previous: Presets,
    idx: usize,
    now: [Values; 2],
    base: [Values; 2],
    scheme: [u32; 4],
) -> Result<(Plan, [Values; 2]), String> {
    let mut next = now;
    let mut plan = Plan::default();

    if prev.choice != 0 && prev.scheme != [0; 4] && prev.scheme != scheme {
        return Err(crate::lang::pick("Вернитесь в предыдущую схему питания и отключите управление батареей перед сменой схемы.", "Switch back to the previous power plan and turn off battery management before changing plans.").into());
    }
    if idx < 3 && p[idx] != previous[idx] {
        next[0] = resolve(p, base[0], idx)
    }
    if n != 0 {
        let old = if prev.choice != 0 && prev.scheme == scheme {
            prev.old
        } else {
            now[1]
        };
        plan = Plan {
            choice: n,
            scheme,
            old,
        };
        next[1] = if n == 4 {
            next[0]
        } else {
            resolve(p, base[1], n - 1)
        };
    } else if prev.choice != 0 && prev.scheme == scheme {
        next[1] = prev.old
    }
    Ok((plan, next))
}
#[test]
fn restore_dc() {
    let b = [[0, 0, 2], [1999, 1800, 5]];
    let id = [1, 2, 3, 4];
    let (plan, v) = saved_values(Plan::default(), 4, BASE, BASE, 2, b, b, id).unwrap();
    assert_eq!(v, [b[0]; 2]);
    let conf = "0 ".repeat(18) + &plan.encode();
    let saved = Plan::load(&conf);
    assert_eq!(saved.choice, 4);
    let (off, after) = saved_values(saved, 0, BASE, BASE, 2, v, b, id).unwrap();
    assert_eq!(after, b);
    assert_eq!(off.choice, 0);
    assert_eq!(Plan::load(&"0 ".repeat(26)).choice, 0);
}

#[test]
fn cable_config() {
    let b = [[0, 0, 2], [2400, 1900, 5]];
    let id = [1, 2, 3, 4];
    let (plan, mut values) = saved_values(Plan::default(), 1, BASE, BASE, 2, b, b, id).unwrap();
    let conf = "0 ".repeat(18) + &plan.encode();
    assert!(cable_enabled(&conf));
    let mut current = Plan::load(&(conf.clone() + " 0"));
    assert!(!cable_enabled(&(conf + " 0")));
    for n in [2, 3, 4, 1, 0] {
        (current, values) = saved_values(current, n, BASE, BASE, 2, values, b, id).unwrap();
    }
    assert_eq!(values, b);
}
