//! Main window: aircraft model, output directory, list of files.
//!
//! Built with winsafe, a thin wrapper over native Win32 controls. Positions and
//! sizes are given at 100 % display scale and converted with `gui::dpi`, so that the
//! window keeps its proportions at 125, 150 or 200 %. The layout follows the mockup
//! in `docs/mockups/Main.dc.html`.

use std::path::Path;
use std::rc::Rc;

use winsafe::{self as w, co, gui, prelude::*};

use crate::files::{self, Mode};
use crate::{config, results_window};

/// Title of the main window and of the message boxes.
pub const TITLE: &str = "Copy-Lot";

/// Icon resource ID, declared in `app.rc`.
const ICON_ID: u16 = 1;

/// Akkodis logo bitmap matching the display scale (100, 125, 150 or 200 %).
///
/// Bitmaps 101 to 104 in `app.rc`, one per scale, drawn by `tools/make-assets.ps1`:
/// a static control shows a bitmap at its own size, so a single bitmap would be
/// blurred or tiny at other scales. `gui::dpi_x(100)` is the current scale in
/// percent; the thresholds sit halfway between two bitmaps. The returned `#<id>`
/// text is how a static control names a resource.
fn logo_resource() -> String {
    let id = match gui::dpi_x(100) {
        ..=112 => 101,
        113..=137 => 102,
        138..=175 => 103,
        _ => 104,
    };
    format!("#{id}")
}

/// Opens the main window and runs until it is closed. Any unexpected error is shown
/// in a message box rather than lost, since there is no console.
pub fn run() {
    if let Err(err) = try_run() {
        w::HWND::NULL
            .MessageBox(&err.to_string(), TITLE, co::MB::ICONERROR)
            .ok();
    }
}

/// Reads the configuration, then runs the window. An invalid `copy-lot.ini` is shown
/// and ends the application: without sources there is nothing to do.
fn try_run() -> w::AnyResult<()> {
    // Required by the folder picker (COM).
    let _com = w::CoInitializeEx(co::COINIT::APARTMENTTHREADED | co::COINIT::DISABLE_OLE1DDE)?;
    let sources = match config::load() {
        Ok(sources) => sources,
        Err(message) => {
            w::HWND::NULL.MessageBox(&message, TITLE, co::MB::ICONERROR)?;
            return Ok(());
        }
    };
    let window = MainWindow::new(sources);
    window.wnd.run_main(None)?;
    Ok(())
}

/// The window and its controls. winsafe controls are cheap handles, so the struct
/// is cloned into each event handler.
#[derive(Clone)]
struct MainWindow {
    wnd: gui::WindowMain,
    /// Aircraft models, in the order of `copy-lot.ini`.
    model: gui::ComboBox,
    /// Output directory, typed or chosen with Browse….
    output: gui::Edit,
    browse: gui::Button,
    /// The pasted list of names.
    file_list: gui::Edit,
    analyze: gui::Button,
    retrieve: gui::Button,
    /// Logo and text labels: never read, kept so that they live as long as the window.
    _labels: Rc<Vec<gui::Label>>,
    /// Sources from `copy-lot.ini`; index `i` matches item `i` of the model list.
    sources: Rc<Vec<config::Source>>,
}

impl MainWindow {
    /// Creates the controls; winsafe creates the actual Win32 windows when the main
    /// window opens.
    fn new(sources: Vec<config::Source>) -> Self {
        let wnd = gui::WindowMain::new(gui::WindowMainOpts {
            title: TITLE,
            class_icon: gui::Icon::Id(ICON_ID),
            size: gui::dpi(600, 425),
            ..Default::default()
        });
        let label = |text: &str, x: i32, y: i32| {
            gui::Label::new(
                &wnd,
                gui::LabelOpts {
                    text,
                    position: gui::dpi(x, y),
                    ..Default::default()
                },
            )
        };
        // Static control showing a bitmap resource, named by its "#<id>" text.
        let logo = gui::Label::new(
            &wnd,
            gui::LabelOpts {
                text: &logo_resource(),
                position: gui::dpi(20, 365),
                size: gui::dpi(150, 44),
                control_style: co::SS::BITMAP,
                ..Default::default()
            },
        );
        let labels = vec![
            logo,
            label("Model:", 20, 23),
            label("Output directory:", 20, 59),
            label(
                "Files to retrieve (paste an Excel column here, one name per line, without .pptx):",
                20,
                96,
            ),
        ];
        let models: Vec<&str> = sources.iter().map(|s| s.model.as_str()).collect();
        let model = gui::ComboBox::new(
            &wnd,
            gui::ComboBoxOpts {
                position: gui::dpi(170, 20),
                width: gui::dpi_x(220),
                items: &models,
                selected_item: Some(0),
                ..Default::default()
            },
        );
        let output = gui::Edit::new(
            &wnd,
            gui::EditOpts {
                position: gui::dpi(170, 56),
                width: gui::dpi_x(300),
                ..Default::default()
            },
        );
        let browse = gui::Button::new(
            &wnd,
            gui::ButtonOpts {
                text: "Browse…",
                position: gui::dpi(478, 55),
                width: gui::dpi_x(100),
                ..Default::default()
            },
        );
        let file_list = gui::Edit::new(
            &wnd,
            gui::EditOpts {
                position: gui::dpi(20, 118),
                width: gui::dpi_x(558),
                height: gui::dpi_y(240),
                control_style: co::ES::MULTILINE | co::ES::WANTRETURN | co::ES::AUTOVSCROLL,
                window_style: co::WS::CHILD
                    | co::WS::GROUP
                    | co::WS::TABSTOP
                    | co::WS::VISIBLE
                    | co::WS::VSCROLL,
                ..Default::default()
            },
        );
        // Both buttons are enabled once the list has content.
        let disabled =
            co::WS::CHILD | co::WS::GROUP | co::WS::TABSTOP | co::WS::VISIBLE | co::WS::DISABLED;
        let analyze = gui::Button::new(
            &wnd,
            gui::ButtonOpts {
                text: "Analyze",
                position: gui::dpi(298, 372),
                width: gui::dpi_x(100),
                height: gui::dpi_y(30),
                window_style: disabled,
                ..Default::default()
            },
        );
        let retrieve = gui::Button::new(
            &wnd,
            gui::ButtonOpts {
                text: "Retrieve sources",
                position: gui::dpi(408, 372),
                width: gui::dpi_x(170),
                height: gui::dpi_y(30),
                window_style: disabled,
                ..Default::default()
            },
        );

        let window = Self {
            wnd,
            model,
            output,
            browse,
            file_list,
            analyze,
            retrieve,
            _labels: Rc::new(labels),
            sources: Rc::new(sources),
        };
        window.events();
        window
    }

    /// Connects the controls to their handlers.
    fn events(&self) {
        let this = self.clone();
        self.browse.on().bn_clicked(move || this.choose_output());
        // Any character, even a space, enables the buttons; the list is cleaned on click.
        let this = self.clone();
        self.file_list.on().en_change(move || {
            let has_text = !text_of(&this.file_list)?.is_empty();
            this.analyze.hwnd().EnableWindow(has_text);
            this.retrieve.hwnd().EnableWindow(has_text);
            Ok(())
        });
        let this = self.clone();
        self.analyze.on().bn_clicked(move || this.process(Mode::Analyze));
        let this = self.clone();
        self.retrieve.on().bn_clicked(move || this.process(Mode::Retrieve));
    }

    /// Runs Analyze or Retrieve sources: checks the input in the order the user fills
    /// it in, stops at the first problem with a message, then shows the results.
    /// Nothing is read from the directories before the list and the paths are valid.
    fn process(&self, mode: Mode) -> w::AnyResult<()> {
        let names = files::prepare(&text_of(&self.file_list)?);
        if names.is_empty() {
            return self.warn(match mode {
                Mode::Analyze => "Nothing to analyze.",
                Mode::Retrieve => "Nothing to retrieve.",
            });
        }
        let Some(index) = self.model.items().selected_index() else {
            return self.warn("Choose a model.");
        };
        let source = &self.sources[index as usize].directory;
        let output_text = text_of(&self.output)?;
        let output_text = output_text.trim();
        if output_text.is_empty() {
            return self.warn("Choose an output directory.");
        }
        let output = Path::new(output_text);
        let checks = files::check_source(source)
            .and_then(|()| files::check_output(output))
            .and_then(|()| match mode {
                // The analysis writes nothing, not even the probe file.
                Mode::Analyze => Ok(()),
                Mode::Retrieve => files::check_writable(output),
            });
        if let Err(message) = checks {
            return self.warn(&message);
        }
        let lines = files::process(&names, source, output, mode);
        results_window::show(&self.wnd, lines)
    }

    /// Shows a warning box over the main window.
    fn warn(&self, message: &str) -> w::AnyResult<()> {
        self.wnd.hwnd().MessageBox(message, TITLE, co::MB::ICONWARNING)?;
        Ok(())
    }

    /// Browse…: the Windows folder picker, which writes the chosen folder into the
    /// output field. Cancelling leaves the field as it was.
    fn choose_output(&self) -> w::AnyResult<()> {
        let dialog = w::CoCreateInstance::<w::IFileOpenDialog>(
            &co::CLSID::FileOpenDialog,
            None::<&w::IUnknown>,
            co::CLSCTX::INPROC_SERVER,
        )?;
        // Folders only, and only real file system paths (no Libraries, no Phone).
        dialog.SetOptions(dialog.GetOptions()? | co::FOS::PICKFOLDERS | co::FOS::FORCEFILESYSTEM)?;
        dialog.SetTitle("Output directory")?;
        if dialog.Show(self.wnd.hwnd())? {
            let path = dialog
                .GetResult()?
                .GetDisplayName(co::SIGDN::FILESYSPATH)?;
            self.output.set_text(&path)?;
        }
        Ok(())
    }
}

/// Text of an edit control. winsafe reads an empty text as an error when an earlier
/// call left an error code behind, so the code is cleared first.
fn text_of(edit: &gui::Edit) -> w::SysResult<String> {
    w::SetLastError(co::ERROR::SUCCESS);
    edit.hwnd().GetWindowText()
}
