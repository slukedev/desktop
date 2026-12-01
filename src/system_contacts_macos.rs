//! The Contacts framework side of `system_contacts`.

use std::ptr::NonNull;
use std::sync::{Mutex, PoisonError};

use anyhow::{Result, bail};
use block2::{RcBlock, StackBlock};
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, Bool, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::NSWorkspace;
use objc2_contacts::{
    CNAuthorizationStatus, CNContact, CNContactEmailAddressesKey, CNContactFamilyNameKey,
    CNContactFetchRequest, CNContactFormatter, CNContactFormatterStyle, CNContactGivenNameKey,
    CNContactIdentifierKey, CNContactNicknameKey, CNContactOrganizationNameKey, CNContactStore,
    CNContactStoreDidChangeNotification, CNContactThumbnailImageDataKey, CNEntityType,
    CNKeyDescriptor, CNLabeledValue,
};
use objc2_foundation::{
    NSArray, NSBundle, NSError, NSNotification, NSNotificationCenter, NSString, NSURL, ns_string,
};

use super::{
    Access, Collector, PRIVACY_CONTACTS, Signal, SystemContact, clip, label_text, push_email,
};

/// Contacts ends the process on first use in a build without a usage description, as a
/// bare `cargo run` binary is; such a build reads as restricted instead.
fn described() -> bool {
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(ns_string!("NSContactsUsageDescription"))
        .is_some()
}

fn raw_status() -> CNAuthorizationStatus {
    // SAFETY: documented as thread safe, and it touches no contact data.
    unsafe { CNContactStore::authorizationStatusForEntityType(CNEntityType::Contacts) }
}

pub(super) fn status() -> Access {
    if !described() {
        return Access::Restricted;
    }
    Access::from_status(raw_status().0)
}

pub(super) fn request_access(done: impl FnOnce(Access) + Send + 'static) {
    if !described() {
        done(Access::Restricted);
        return;
    }
    // SAFETY: a plain initializer.
    let store = unsafe { CNContactStore::new() };
    let done = Mutex::new(Some(done));
    let kept = store.clone();
    let block = RcBlock::new(move |granted: Bool, _error: *mut NSError| {
        let _store = &kept;
        let done = done.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(done) = done {
            // The status can lag behind the answer just given.
            let access = if granted.as_bool() {
                Access::Authorized
            } else {
                Access::from_status(raw_status().0)
            };
            done(access);
        }
    });
    // SAFETY: the block is copied by Contacts and keeps the store it was asked on alive.
    unsafe { store.requestAccessForEntityType_completionHandler(CNEntityType::Contacts, &block) };
}

/// The properties read from each card; reading any other one raises an exception.
fn keys() -> Retained<NSArray<ProtocolObject<dyn CNKeyDescriptor>>> {
    // SAFETY: the framework's immutable key constants and a class method without state.
    let (names, full_name) = unsafe {
        (
            [
                CNContactIdentifierKey,
                CNContactGivenNameKey,
                CNContactFamilyNameKey,
                CNContactNicknameKey,
                CNContactOrganizationNameKey,
                CNContactEmailAddressesKey,
                CNContactThumbnailImageDataKey,
            ],
            CNContactFormatter::descriptorForRequiredKeysForStyle(
                CNContactFormatterStyle::FullName,
            ),
        )
    };
    let mut keys: Vec<&ProtocolObject<dyn CNKeyDescriptor>> = names
        .iter()
        .map(|name| ProtocolObject::from_ref(*name))
        .collect();
    keys.push(&full_name);
    NSArray::from_slice(&keys)
}

pub(super) fn read_all() -> Result<Vec<SystemContact>> {
    if MainThreadMarker::new().is_some() {
        bail!("Contacts are read off the main thread");
    }
    if status() != Access::Authorized {
        bail!("Nimbra has no access to Contacts");
    }
    let keys = keys();
    // SAFETY: a plain initializer, on this thread only.
    let store = unsafe { CNContactStore::new() };
    let me = autoreleasepool(|_| {
        // SAFETY: the keys are the ones `card` reads.
        let me = unsafe { store.unifiedMeContactWithKeysToFetch_error(&keys) };
        me.ok()
            .map(|me| card(&me, |bytes| bytes <= super::MAX_THUMBNAIL))
    });
    // SAFETY: an initializer given a valid key array.
    let request = unsafe {
        CNContactFetchRequest::initWithKeysToFetch(CNContactFetchRequest::alloc(), &keys)
    };
    let collector = Mutex::new(Collector::new(me));
    let block = StackBlock::new(|contact: NonNull<CNContact>, stop: NonNull<Bool>| {
        autoreleasepool(|_| {
            // SAFETY: Contacts passes a live contact for the length of the call.
            let contact = unsafe { contact.as_ref() };
            let mut collector = collector.lock().unwrap_or_else(PoisonError::into_inner);
            let card = card(contact, |bytes| collector.wants_thumbnail(bytes));
            if !collector.add(card) {
                // SAFETY: `stop` points at the enumeration's own flag during the call.
                unsafe { stop.as_ptr().write(Bool::YES) };
            }
        });
    });
    let mut error = None;
    // SAFETY: the request fetches what `card` reads, and every call of the block ends before
    // this returns, so the collector it borrows outlives it.
    let finished = unsafe {
        store.enumerateContactsWithFetchRequest_error_usingBlock(&request, Some(&mut error), &block)
    };
    let collector = collector
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner);
    if !collector.read_whole(finished, error.is_some()) {
        let reason = error.map_or_else(
            || "unknown error".to_owned(),
            |e| e.localizedDescription().to_string(),
        );
        bail!("Contacts could not be read: {reason}");
    }
    Ok(collector.finish())
}

/// A card as the engine takes it, copying its thumbnail only when `wants_thumbnail` agrees
/// to its size.
fn card(contact: &CNContact, wants_thumbnail: impl Fn(usize) -> bool) -> SystemContact {
    let text = |value: Retained<NSString>| clip(value.to_string());
    // SAFETY: every property read here is among `keys()`, so none raises.
    unsafe {
        let mut emails = Vec::new();
        let addresses = contact.emailAddresses();
        for labeled in addresses.iter().take(super::MAX_EMAILS * 4) {
            let raw = labeled.label();
            let localized = raw
                .as_deref()
                .map(|raw| CNLabeledValue::<NSString>::localizedStringForLabel(raw).to_string());
            let label = label_text(
                raw.map(|raw| raw.to_string()).as_deref(),
                localized.as_deref(),
            );
            push_email(&mut emails, &labeled.value().to_string(), label);
        }
        if emails.is_empty() {
            return SystemContact::default();
        }
        let thumbnail = contact
            .thumbnailImageData()
            .filter(|data| wants_thumbnail(data.length()))
            .map(|data| data.to_vec());
        SystemContact {
            identifier: contact.identifier().to_string(),
            name: CNContactFormatter::stringFromContact_style(
                contact,
                CNContactFormatterStyle::FullName,
            )
            .map(text)
            .unwrap_or_default(),
            given: text(contact.givenName()),
            family: text(contact.familyName()),
            nickname: text(contact.nickname()),
            organization: text(contact.organizationName()),
            emails,
            thumbnail,
            is_me: false,
        }
    }
}

pub(super) struct Observer {
    observer: Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    _store: Option<Retained<CNContactStore>>,
}

/// Holds a store while it watches: Contacts posts its change notification to processes
/// that have one.
pub(super) fn observe(signal: Signal) -> Observer {
    if !described() {
        return Observer {
            observer: None,
            _store: None,
        };
    }
    let block = RcBlock::new(move |_: NonNull<NSNotification>| signal.ping());
    // SAFETY: the framework's constant name, no sender filter, and no queue, so the block
    // runs on the posting thread, where it only sends on a channel.
    let observer = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(CNContactStoreDidChangeNotification),
            None,
            None,
            &block,
        )
    };
    Observer {
        observer: Some(observer),
        // SAFETY: a plain initializer.
        _store: Some(unsafe { CNContactStore::new() }),
    }
}

impl Drop for Observer {
    fn drop(&mut self) {
        if let Some(observer) = self.observer.take() {
            let observer: &AnyObject = observer.as_ref();
            // SAFETY: the token `addObserverForName` returned.
            unsafe { NSNotificationCenter::defaultCenter().removeObserver(observer) };
        }
    }
}

pub(super) fn open_privacy_settings() {
    let workspace = NSWorkspace::sharedWorkspace();
    for link in PRIVACY_CONTACTS {
        if NSURL::URLWithString(&NSString::from_str(link))
            .is_some_and(|url| workspace.openURL(&url))
        {
            return;
        }
    }
}
