//! Parts of Strax that do not depend on the window toolkit, so they can be
//! tested without a window.

pub mod appearance;
pub mod byte_editor;
pub mod compare;
pub mod dialog_focus;
pub mod display;
pub mod document_map;
pub mod extension_thread;
pub mod file_tree;
pub mod find_in_files;
pub mod folders;
pub mod git;
pub mod highlights;
pub mod icons;
pub mod instance;
pub mod keymap;
pub mod loader;
pub mod local_time;
pub mod logo;
pub mod paths;
pub mod persist;
pub mod program;
pub mod quick_open;
pub mod random;
pub mod recovery;
pub mod remote;
pub mod restore;
pub mod ribbon;
pub mod row_window;
pub mod settings_file;
pub mod sftp;
pub mod syntax_thread;
pub mod tabs;
pub mod terminal;
pub mod update;
pub mod view_lines;
