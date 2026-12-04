//! macOS: files the Finder hands to Strax. A double-click, "Open With" and
//! a drop on the Dock icon do not start Strax with arguments; they send the
//! open-documents Apple Event (`kAEOpenDocuments`), at launch and to a
//! running Strax alike.
//!
//! Neither iced 0.14 nor winit 0.30 pass the event on, and winit installs
//! an application delegate of its own that it expects to stay (checked in
//! the sources of winit 0.30.13). So a handler of our own replaces AppKit's
//! for this one event. AppKit installs its handlers before
//! `applicationWillFinishLaunching:`, and a handler installed then replaces
//! AppKit's (Apple, "How Cocoa Applications Handle Apple Events"). At
//! launch the event arrives before `applicationDidFinishLaunching:`, so
//! before winit creates any window.

use std::cell::Cell;
use std::path::PathBuf;

use iced::futures::channel::mpsc;
use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplicationDidFinishLaunchingNotification, NSApplicationWillFinishLaunchingNotification,
};
use objc2_foundation::{
    NSAppleEventDescriptor, NSAppleEventManager, NSNotification, NSNotificationCenter,
    NSObjectProtocol,
};

use crate::HandOverAtLaunch;

/// Four-character codes from AppleEvents.h; the values are those in
/// objc2-core-services 0.3.2.
const CORE_EVENT_CLASS: u32 = u32::from_be_bytes(*b"aevt");
const OPEN_DOCUMENTS: u32 = u32::from_be_bytes(*b"odoc");
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");
/// Descriptor types that refer to a file (AEDataModel.h): file URL, alias,
/// bookmark data and FSRef. The Finder sends file URLs.
const FILE_REFERENCES: [u32; 4] = [
    u32::from_be_bytes(*b"furl"),
    u32::from_be_bytes(*b"alis"),
    u32::from_be_bytes(*b"bmrk"),
    u32::from_be_bytes(*b"fsrf"),
];

struct Ivars {
    sender: mpsc::UnboundedSender<Vec<PathBuf>>,
    /// Taken by the first event of the launch, or when the launch is over.
    at_launch: Cell<Option<HandOverAtLaunch>>,
}

define_class!(
    // SAFETY: NSObject has no requirements for subclasses, and
    // `OpenDocuments` does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[ivars = Ivars]
    struct OpenDocuments;

    // SAFETY: each signature matches its selector as the caller sends it:
    // the notification center passes one NSNotification, the Apple Event
    // manager the event and the reply; nothing is returned.
    impl OpenDocuments {
        #[unsafe(method(applicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &NSNotification) {
            self.install();
        }

        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            self.launch_finished();
        }

        #[unsafe(method(handleOpenDocuments:withReplyEvent:))]
        fn handle_open_documents(
            &self,
            event: &NSAppleEventDescriptor,
            _reply: &NSAppleEventDescriptor,
        ) {
            self.open(file_paths(event));
        }
    }

    // SAFETY: the protocol of NSObject, which the superclass implements.
    unsafe impl NSObjectProtocol for OpenDocuments {}
);

impl OpenDocuments {
    fn new(
        sender: mpsc::UnboundedSender<Vec<PathBuf>>,
        at_launch: Option<HandOverAtLaunch>,
    ) -> Retained<Self> {
        let this = Self::alloc().set_ivars(Ivars {
            sender,
            at_launch: Cell::new(at_launch),
        });
        // SAFETY: `init` of NSObject, the superclass, on a fresh object.
        unsafe { msg_send![super(this), init] }
    }

    /// Replaces AppKit's handler for the open-documents event.
    fn install(&self) {
        let manager = NSAppleEventManager::sharedAppleEventManager();
        // SAFETY: `handleOpenDocuments:withReplyEvent:` is a method of this
        // class with the signature the Apple Event manager calls: the event
        // and the reply, nothing returned. The manager does not keep its
        // handler alive; `listen` never releases this one.
        unsafe {
            manager.setEventHandler_andSelector_forEventClass_andEventID(
                self,
                sel!(handleOpenDocuments:withReplyEvent:),
                CORE_EVENT_CLASS,
                OPEN_DOCUMENTS,
            );
        }
    }

    /// From now on files open in the running application.
    fn launch_finished(&self) {
        drop(self.ivars().at_launch.take());
    }

    fn open(&self, paths: Vec<PathBuf>) {
        if paths.is_empty() {
            return;
        }
        if let Some(at_launch) = self.ivars().at_launch.take() {
            at_launch(&paths);
        }
        // The receiver is gone only when the application has ended.
        let _ = self.ivars().sender.unbounded_send(paths);
    }
}

/// Installs the handler for files from the Finder, the Dock and "Open
/// With"; their paths arrive at the returned receiver. Call this on the
/// main thread before the event loop runs. `at_launch` gets the files of
/// the launch first.
pub fn listen(at_launch: Option<HandOverAtLaunch>) -> mpsc::UnboundedReceiver<Vec<PathBuf>> {
    let (sender, receiver) = mpsc::unbounded();
    let handler = OpenDocuments::new(sender, at_launch);
    let center = NSNotificationCenter::defaultCenter();
    // SAFETY: both selectors name methods of `OpenDocuments` that take the
    // notification and return nothing. The names are AppKit's constants,
    // set before `main` runs.
    unsafe {
        center.addObserver_selector_name_object(
            &handler,
            sel!(applicationWillFinishLaunching:),
            Some(NSApplicationWillFinishLaunchingNotification),
            None,
        );
        center.addObserver_selector_name_object(
            &handler,
            sel!(applicationDidFinishLaunching:),
            Some(NSApplicationDidFinishLaunchingNotification),
            None,
        );
    }
    // Neither the notification center nor the Apple Event manager keeps the
    // handler alive, and it is needed until the process ends.
    std::mem::forget(handler);
    receiver
}

/// The files of an open-documents event: its direct object is a list of
/// file references, or a single one. Items that are no file are skipped.
fn file_paths(event: &NSAppleEventDescriptor) -> Vec<PathBuf> {
    let Some(files) = event.paramDescriptorForKeyword(DIRECT_OBJECT) else {
        return Vec::new();
    };
    let count = files.numberOfItems();
    let items: Vec<Retained<NSAppleEventDescriptor>> = if count > 0 {
        // The items of a list are counted from 1.
        (1..=count)
            .filter_map(|index| files.descriptorAtIndex(index))
            .collect()
    } else {
        vec![files]
    };
    items
        .iter()
        // fileURLValue coerces other types too: it made a path of the text
        // "not a file" in the macOS CI.
        .filter(|item| FILE_REFERENCES.contains(&item.descriptorType()))
        .filter_map(|item| item.fileURLValue())
        .filter_map(|url| url.path())
        .map(|path| PathBuf::from(path.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::ptr::NonNull;
    use std::rc::Rc;

    use objc2_foundation::{NSString, NSURL};

    use super::*;

    fn file(path: &str) -> Retained<NSAppleEventDescriptor> {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        NSAppleEventDescriptor::descriptorWithFileURL(&url)
    }

    fn open_documents_event(
        direct_object: &NSAppleEventDescriptor,
    ) -> Retained<NSAppleEventDescriptor> {
        let event =
            NSAppleEventDescriptor::appleEventWithEventClass_eventID_targetDescriptor_returnID_transactionID(
                CORE_EVENT_CLASS,
                OPEN_DOCUMENTS,
                None,
                // kAutoGenerateReturnID, kAnyTransactionID
                -1,
                0,
            );
        event.setParamDescriptor_forKeyword(direct_object, DIRECT_OBJECT);
        event
    }

    fn list(paths: &[&str]) -> Retained<NSAppleEventDescriptor> {
        let list = NSAppleEventDescriptor::listDescriptor();
        for path in paths {
            // Index 0 appends.
            list.insertDescriptor_atIndex(&file(path), 0);
        }
        list
    }

    #[test]
    fn the_files_of_an_open_documents_event_keep_their_order() {
        let event = open_documents_event(&list(&["/tmp/b.txt", "/Users/someone/My Notes/a.md"]));
        assert_eq!(
            file_paths(&event),
            [
                PathBuf::from("/tmp/b.txt"),
                PathBuf::from("/Users/someone/My Notes/a.md"),
            ]
        );
    }

    #[test]
    fn a_single_file_outside_a_list_is_read_too() {
        let event = open_documents_event(&file("/tmp/single.txt"));
        assert_eq!(file_paths(&event), [PathBuf::from("/tmp/single.txt")]);
    }

    #[test]
    fn an_event_without_files_opens_nothing() {
        let event = open_documents_event(&NSAppleEventDescriptor::descriptorWithString(
            &NSString::from_str("not a file"),
        ));
        assert!(file_paths(&event).is_empty());
    }

    #[test]
    fn the_installed_handler_receives_open_documents_events() {
        let (sender, mut receiver) = mpsc::unbounded();
        let handler = OpenDocuments::new(sender, None);
        handler.install();
        let event = open_documents_event(&list(&["/tmp/dispatched.txt"]));
        let reply = NSAppleEventDescriptor::nullDescriptor();
        let manager = NSAppleEventManager::sharedAppleEventManager();
        let status = {
            let event = NonNull::new(event.aeDesc().cast_mut()).expect("event");
            let reply = NonNull::new(reply.aeDesc().cast_mut()).expect("reply");
            // SAFETY: both descriptors live until the end of the test, and
            // the handler, which takes no reference constant, is alive while
            // it is installed.
            unsafe {
                manager.dispatchRawAppleEvent_withRawReply_handlerRefCon(
                    event,
                    reply,
                    std::ptr::null_mut(),
                )
            }
        };
        manager.removeEventHandlerForEventClass_andEventID(CORE_EVENT_CLASS, OPEN_DOCUMENTS);
        assert_eq!(status, 0, "OSErr");
        assert_eq!(
            receiver.try_recv().expect("a message"),
            vec![PathBuf::from("/tmp/dispatched.txt")]
        );
    }

    #[test]
    fn the_files_of_the_launch_go_to_the_launch_first_and_then_open_here() {
        let (sender, mut receiver) = mpsc::unbounded();
        let seen = Rc::new(Cell::new(Vec::new()));
        let at_launch: HandOverAtLaunch = Box::new({
            let seen = Rc::clone(&seen);
            move |paths| seen.set(paths.to_vec())
        });
        let handler = OpenDocuments::new(sender, Some(at_launch));
        handler.open(vec![PathBuf::from("/tmp/launch.txt")]);
        assert_eq!(seen.take(), [PathBuf::from("/tmp/launch.txt")]);
        assert_eq!(
            receiver.try_recv().expect("a message"),
            vec![PathBuf::from("/tmp/launch.txt")]
        );
    }

    #[test]
    fn files_after_the_launch_open_here_only() {
        let (sender, mut receiver) = mpsc::unbounded();
        let called = Rc::new(Cell::new(false));
        let at_launch: HandOverAtLaunch = Box::new({
            let called = Rc::clone(&called);
            move |_| called.set(true)
        });
        let handler = OpenDocuments::new(sender, Some(at_launch));
        handler.launch_finished();
        handler.open(vec![PathBuf::from("/tmp/later.txt")]);
        assert!(!called.get());
        assert_eq!(
            receiver.try_recv().expect("a message"),
            vec![PathBuf::from("/tmp/later.txt")]
        );
    }
}
