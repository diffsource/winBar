//! Hides taskbar buttons of chosen programs, presentation-only programs and, with the focus
//! lens, every app but the active one (ProgramHider in TaskbarExtras.cs).
//!
//! `ITaskbarList::DeleteTab` removes a window's button; `AddTab` puts it back. The C# build
//! rescans every 2 s; here a scan runs only when an input changed or a new top-level window
//! appeared (shell hook), and after an Explorer restart.

use crate::bindings::*;
use crate::cycle;

#[derive(Default)]
pub struct ProgramHider {
    list: Option<ITaskbarList>,
    /// Windows whose button we removed, with the EXE path at that time.
    hidden: Vec<(isize, String)>,
    selected: Vec<String>,
    lens: bool,
    reveal: bool,
    focused: isize,
}

/// What a scan should hide, given the visible app windows.
fn to_hide(
    windows: &[(isize, &str)],
    selected: &[String],
    lens: bool,
    reveal: bool,
    focused: isize,
) -> Vec<isize> {
    // The lens needs an app in front: on the desktop or Start, nothing is hidden.
    let lens = lens && !reveal && windows.iter().any(|&(w, _)| w == focused);
    windows
        .iter()
        .filter(|&&(window, path)| {
            selected.iter().any(|p| p.eq_ignore_ascii_case(path)) || (lens && window != focused)
        })
        .map(|&(window, _)| window)
        .collect()
}

impl ProgramHider {
    /// True while the hider has something to do or undo: the shell hook is then needed.
    pub fn active(&self) -> bool {
        !self.selected.is_empty() || self.lens || !self.hidden.is_empty()
    }

    /// New inputs; scans only if one of them changed. `focused` and `reveal` matter only with the lens.
    pub fn update(&mut self, selected: Vec<String>, lens: bool, reveal: bool, focused: isize) {
        let (reveal, focused) = if lens { (reveal, focused) } else { (false, 0) };
        if selected == self.selected
            && lens == self.lens
            && reveal == self.reveal
            && focused == self.focused
        {
            return;
        }
        self.selected = selected;
        self.lens = lens;
        self.reveal = reveal;
        self.focused = focused;
        self.refresh();
    }

    /// Explorer restarted and re-created every button.
    pub fn explorer_restarted(&mut self) {
        self.hidden.clear();
        self.refresh();
    }

    pub fn refresh(&mut self) {
        if !self.active() {
            return;
        }
        let Some(list) = self.list() else { return };
        let windows = cycle::app_windows();
        let current: Vec<(isize, &str)> = windows
            .iter()
            .map(|w| (w.handle as isize, w.path.as_str()))
            .collect();
        let hide = to_hide(
            &current,
            &self.selected,
            self.lens,
            self.reveal,
            self.focused,
        );
        self.hidden.retain(|(window, path)| {
            // Gone, or the handle now belongs to another program: forget it.
            let Some(&(_, now)) = current.iter().find(|(w, _)| w == window) else {
                return false;
            };
            if !now.eq_ignore_ascii_case(path) {
                return false;
            }
            if hide.contains(window) {
                return true;
            }
            let _ = unsafe { list.AddTab(*window as HWND) };
            false
        });
        // Removed again even when already hidden: Windows re-adds the button when a program
        // shows its window again (from the tray, say), and DeleteTab twice does no harm.
        for &(window, path) in &current {
            if hide.contains(&window)
                && unsafe { list.DeleteTab(window as HWND) }.is_ok()
                && !self.hidden.iter().any(|(w, _)| *w == window)
            {
                self.hidden.push((window, path.to_string()));
            }
        }
    }

    /// Puts every removed button back (exit).
    pub fn release(&mut self) {
        self.selected.clear();
        self.lens = false;
        self.refresh();
        self.hidden.clear();
    }

    fn list(&mut self) -> Option<ITaskbarList> {
        if self.list.is_none() {
            let list: Option<ITaskbarList> = crate::colors::create(&TaskbarList);
            self.list = list.filter(|l| unsafe { l.HrInit() }.is_ok());
        }
        self.list.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lens_hides_all_but_the_active_app_unless_revealed() {
        let windows = [(1, r"C:\a.exe"), (2, r"C:\b.exe"), (3, r"C:\B.EXE")];
        let selected = vec![r"c:\b.exe".to_string()];
        assert_eq!(to_hide(&windows, &selected, false, false, 0), [2, 3]);
        assert_eq!(to_hide(&windows, &[], true, false, 1), [2, 3]);
        assert_eq!(to_hide(&windows, &[], true, true, 1), Vec::<isize>::new());
        // Desktop in front: the lens hides nothing.
        assert_eq!(to_hide(&windows, &[], true, false, 99), Vec::<isize>::new());
    }
}
