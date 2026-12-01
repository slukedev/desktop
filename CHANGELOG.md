# Nimbra changelog

## [Unreleased]

### Fixed
- **Notices stay with Nimbra.** A message such as "1 account(s) could not be checked" no longer pops up over other apps when a background check finishes. Notices wait until you're back in Nimbra, and one on screen goes away when you switch to another app. Thanks, [slukedev](https://github.com/slukedev).

## [0.1.20] - 2026-12-01

### Added
- **Drag conversations to the sidebar.** Drag a conversation (or several picked ones) onto Inbox, All inboxes or an account to bring it back to the inbox, onto Done, Trash or Spam to move it there, onto Starred to star it, onto Snoozed to snooze it, or onto a label to add it. The place you drop on lights up, and Undo works as with the keys.
- **Shared signatures.** In Settings › Composing › Signatures, turn on Use in every account and the signature is in all your accounts, marked with a small people icon. A change to it shows in every account, and each account still picks its own default.

### Changed
- **Inbox zero shows right away.** An inbox or a Split Inbox tab with nothing in it shows Inbox zero at once while Nimbra checks for new mail, with a light running along the horizon when the check takes a while, instead of a loading skeleton.

### Fixed
- **No more "Not all here yet" while mail is still coming.** Right after opening, or when Gmail asks Nimbra to slow down, a mailbox or All inboxes keeps loading and tries again by itself instead of saying the rest could not be checked.
- **No flashing loading line when switching accounts.** The line only shows for a check that takes a while, and fades in and out.

## [0.1.19] - 2026-11-30

### Added
- **Loading Gmail for the first time.** After you add an account, the card at the bottom of the window (the one updates use) says Nimbra is loading your mail for the first time, with a bar and how many conversations are in so far, until the download is done.

### Fixed
- **No error when Gmail asks Nimbra to slow down.** Gmail limits how fast an app may ask for mail, and right after signing in Nimbra could pass that limit and show "Something went wrong". Now the inbox keeps loading and tries again by itself, waiting longer each time; after a while it says Gmail asked it to slow down, without asking anything of you.
- **Long addresses stay on one line in the sidebar.** The address under Settings ends in "…" when it doesn't fit, instead of breaking onto a second line.
- **Restore and Not spam stay inside their banner.** In a narrow window the sentence wraps and the button keeps its place.

## [0.1.18] - 2026-11-30

### Added
- **Choose the app icon.** Settings › Appearance has an App Icon section with eleven icons beside the default: Daybreak, Borealis, Ember, Tide, Graphite, Paper, Full Moon, Synthwave, Sakura, Spectrum and Luxe. The one you pick shows in the Dock right away and stays there, also while Nimbra is closed.
- **Compose from Inbox zero.** With the inbox cleared, a Compose button sits in the top right corner, so a new message is one click away without the list.

### Fixed
- **Typing always reaches the field you click.** After you clicked inside an email and then moved on (to another conversation, or to an empty inbox), the keyboard could stay with that email, out of sight: a new message's To field showed its cursor but took no typing. The email now gives the keyboard back as soon as it leaves the screen.

## [0.1.17] - 2026-11-30

### Added
- **Write several messages at once.** Each window has a message of its own: reply in a message's own window while another reply is open in the main window, pop a message out into its own window and start the next one, and switch between them as you like. Each keeps its own text, its own "Save this draft?" question and its own drafts saving in the background, and closing a window asks only about the message written in it. Quitting still finishes or saves every one of them.
- **The subject can be selected and copied.** Drag across an open email's subject, or from it into the message under it, and ⌘C copies it, as with the message's text. It copies as written, on one line, however the reader breaks it.
- **Double-click a word, triple-click a line.** In the reader, a double-click selects the word under the pointer and a triple-click the whole subject or paragraph, ready for ⌘C or Copy.
- **Right-click to copy.** Right-click the subject or a message's text for a menu with Copy: it copies what is selected, or the word under the pointer when nothing there is.
- **Sender pictures on notifications.** New-mail notifications show the sender's picture beside the text. A picture not found within a second is left out, so notifications are never held back. Turn it off in Settings › Notifications › Show sender pictures. Thanks, [slukedev](https://github.com/slukedev).
- **Encrypted DNS for profile pictures.** Settings › Privacy & Security › Profile Pictures has Encrypted DNS, on by default: picture sites and their logo records are looked up at 1.1.1.1 over HTTPS, so your network does not see which senders are looked up. Thanks, [slukedev](https://github.com/slukedev).

### Fixed
- **Emails no longer go blank.** macOS can stop the process that draws an email in its original formatting (after sleep, or when memory runs low), which left the message's body empty, under its header, until you switched accounts. Nimbra now notices and draws it again. When an email still can't be shown, the reader says so with a Try again button, instead of a blank.
- **Profile pictures show for far more senders.** iCloud and Yahoo mail now read as verified, contact photos, Gravatar and website icons show unless a message failed its check (only Business Logos still need a pass), brands that publish their logo only on a subdomain get it, and website icons made of old-style images work. Thanks, [slukedev](https://github.com/slukedev).
- **Apple Contacts leaves Profile Pictures while it is off.** It comes back in its place when turned on in Privacy & Security, and its row there reads "N contacts with an email address". Thanks, [slukedev](https://github.com/slukedev).

## [0.1.16] - 2026-11-29

### Added
- **A paperclip shows which threads have files.** A small neutral pill with a paperclip sits right after a thread's subject in the list and in the search panel's results when its messages carry attached files (images shown in the body don't count). A long subject is cut shorter to make room for it, the time never moves, and on a list too narrow to keep enough of the subject it gives way. IMAP and Microsoft accounts show it with the rows; for Gmail it is asked in the background once the rows are shown, so lists open as fast as before and the paperclips appear a moment later.
- **Scheduled.** A mailbox under Snoozed lists the messages waiting to be sent later, soonest first, with who each goes to and when it sends. It is there only while something is scheduled (every account's under All inboxes) and goes away with the last one. Open one to Send now (⇧⌘S), Change time (H) or Cancel schedule (⌫, which leaves it in Drafts; Z undoes it). G then L goes there, and the Send later notice has a View button that opens it.
- **Scheduled drafts stay scheduled.** In Drafts a scheduled draft shows when it sends. Opening it there says so and keeps the time for your edits (it is not sent while you edit it); sending it from the composer sends it now, and deleting it ends the schedule instead of leaving a send that finds nothing.

### Changed
- **The shortcuts sheet has a Compose tab.** The keys for writing a message (Send, Send later, Save draft, Attach files, Tab and Shift-Tab through the fields, the full-page composer, bold, italic and underline, Add a link and Paste without formatting) have a tab of their own, and Write keeps New message, Reply and Reply all, Forward, Undo send and Send a scheduled message now. Select all (⌘A) and Right-click for more actions join Triage; Read in full view and Back to the list move to Window, which also lists Zoom (⌘=, ⌘-, ⌘0). 1 to 5 switch the tabs, and the window is no taller.
- **The reader keeps a readable width.** In a wide window, a message in the native reader stays a comfortable column in the middle of the pane, as it already did in a message's own window, instead of running across the whole pane. An email in its original formatting still takes the pane's width.
- **Split Inbox tabs reach Inbox zero too.** Clearing Primary, Updates, Promotions or Social shows the Inbox zero screen, as the Inbox does, instead of "Nothing in Primary". Not while Unread hides read mail there, or before all of it was checked. Drafts, Sent, labels and the other mailboxes still say "Nothing in …".
- **No mailbox pill over the subject.** The reader no longer repeats the mailbox you opened the thread from (such as Starred or All Mail) over its subject; the thread's labels still show under it, as in the original formatting.
- **Cc Bcc is a button the keyboard reaches.** Tab stops on it, and Space or Return opens the Cc and Bcc fields with the cursor in Cc, as a click does.
- **Attach files and Send later have shortcuts.** ⇧⌘A opens the file picker, as the paperclip does, and ⇧⌘↵ opens the Send later menu (it sends nothing until a time is picked). Both can be changed in Settings › Shortcuts, and the Send later button and the paperclip's tooltip show them.
- **Send later can pick any date.** Its menu is now the Snooze menu's: the quick times on top, then Pick a date for a day and time of your own, which refuses a time already gone. ↑ and ↓ reach Pick a date, and Return or → opens it.
- **Snooze and Send later work from the keyboard alone.** In Pick a date, Tab and Shift-Tab go through the month buttons, the days, Time, the time field and the hours, Quick times and the Snooze or Schedule button, each showing a violet ring. The arrows move the day (a week with ↑ and ↓), Page Up and Page Down a month, Home and End to the week's ends, and the month shown follows; a day gone by can't be reached. In the time field ↑ and ↓ step a quarter hour, and on the hours the arrows move and Return or Space picks one. Return snoozes or schedules, and Esc goes back one step: from the calendar to the times, from the times to closed. Tab also moves through the list of times.
- **Scheduling says to keep Nimbra open.** The notice now reads "Scheduled for tomorrow at 9:00 AM. Keep Nimbra open to send it.", with the time as short as it can be: today or tomorrow, the weekday within the week, the date after that, and the year only when it is not this one. Notices also break their lines only between words, so a word such as "it’s" is no longer split at its apostrophe.

### Fixed
- **The shortcuts sheet lists every mailbox and window key.** Its Go to row now has L for Scheduled, and the Window tab lists Print (⌘P, ⇧⌘P), Minimise (⌘M) and Hide Nimbra (⌘H). The keyboard shortcuts doc is grouped as the sheet is, with every action's default key, including Reply all, Forward, Save draft, the editor's formatting keys and the keys that can't be changed.
- **One highlighted row in menus.** In the toolbar menus and the Snooze menu, the row under the pointer and the row the arrow keys are on are the same one, so two rows never light up at once.
- **Image descriptions stay in the reader's column.** A long description of an image not loaded yet wraps under itself instead of running past the message's text.
- **Sidebar counts keep up with the list.** Trashing, deleting or discarding a draft, saving a new one, sending one, marking done, snoozing, archiving, labelling and marking read or unread now change the Drafts and unread counts at once, for the account and for All inboxes, and Undo puts them back. A mailbox listed whole is counted from its rows, and a count the server sent from before your change no longer brings the old number back for a few seconds.
- **Trashed drafts stay gone.** A draft moved to Trash from one account's Drafts no longer shows again for a moment in All inboxes › Drafts, or any other list kept from before; Undo brings it back there too.
- **Counts under All inboxes match the lists.** The account on screen's Drafts and unread counts are taken from every account's listing too, so they no longer stay at what they were when Nimbra opened (or before a draft was sent or discarded) while you stay under All inboxes.
- **A draft still saving waits in Drafts.** Its row shows dimmed with "Saving to Drafts" and does not open until the save is done, and a draft asked for just as Gmail gives it a new message is asked for once more instead of showing "Requested entity was not found".
- **A composer in its own window closes with its window.** Esc, the close button, Save draft, Discard, Send and Send later close the window too, instead of leaving the message's text showing in an otherwise empty window.
- **Save this draft? answers to the keyboard.** Esc cancels, Return saves and ⌘⌫ discards, and Cancel puts you back in the field you were writing in (To, Subject or the message), instead of always in the message.
- **Tab and Shift-Tab walk the whole composer.** Tab goes From (with more than one account), To, Cc Bcc (or the Cc and Bcc fields), Subject, then the message, and Shift-Tab goes back the same way, from the message to Subject and from Subject to the field above it. A half-typed address becomes a recipient as Tab or Shift-Tab leaves it. In a list in the message, Shift-Tab still moves a nested item back out.
- **From and the composer's menus answer to the keyboard.** With From focused, Space, Return, ↑ or ↓ opens its accounts; in it, and in the Send later menu, ↑ and ↓ move, Return picks and Esc closes only the menu, without asking about the draft.
- **A draft opens again right after it is saved.** Gmail puts a draft that is not a reply in a new thread each time it is saved, so opening its row in Drafts just after (Edit draft, or only selecting it) said "That draft is no longer in Gmail." and then "That draft is still saving." over and over. Its row now follows the draft to its new thread, in every list, and a draft saved in this session is opened by its own id, which a save never changes.
- **The hidden sidebar shows in full over an email in its original formatting.** Bringing it in from the window's left edge while reading a long email showed only its top, as the email covered the rest. The email is now cut short of the sidebar as it slides in and out, without moving or laying out the email again.
- **Switching accounts always opens the Inbox.** Switching to another account right after launch could take it back to the mailbox Nimbra was last left in (its Drafts, say) once its mail had loaded, instead of its Inbox.
- **A draft closed while it was saving no longer stays dimmed.** Closing a composer with Esc just as it saved on its own left its row in Drafts dimmed as "Saving to Drafts" for good, and it could not be opened.

## [0.1.15] - 2026-11-29

### Fixed
- **Drafts lists only what Gmail has.** A draft moved to Trash (or sent or discarded where Nimbra could not see it) no longer stays in Drafts with nothing behind it, and the sidebar's count and the list agree. Drafts kept on this Mac this way are taken out once, at the next launch; Sent, Starred and labels leave out what is in Trash or Spam too. Opening such a row takes it out of the list.
- **Editing a draft keeps its quote as it was.** Saving a draft opened from Drafts sends the message it quotes exactly as the draft had it (its formatting and its "On … wrote:" line included), under what you wrote, once. Before, the quote of a draft written in Gmail could lose its attribution and its formatting, and each save added an empty line and another wrapper around what you wrote.
- **Drafts show your latest edit.** A draft saved again shows what you saved in Drafts, not the copy kept on this Mac from before, and its row keeps its subject while it saves.
- **Drafts show what you wrote for drafts kept from before 0.1.14** too, without the message they quote.

## [0.1.14] - 2026-11-29

### New
- **Profile pictures from more places.** People show a picture instead of initials wherever they appear: the list, the conversation, search and the composer. Settings › Appearance › Profile Pictures lists the sources, asked in the order you drag them into, each with its own switch: Business Logos (the brand's BIMI logo, on as before), Gravatar and Website Icons, both off until you turn them on, since Gravatar is sent a hash of the sender's address and your IP address and a company site sees your IP address. Pictures show only for mail that passed DMARC; initials show at once and the picture fades in when it arrives. Thanks, [slukedev](https://github.com/slukedev).
- **Account pictures.** Outlook and Microsoft 365 accounts show their Microsoft profile photo (one signed in before asks you to sign in again once, from its row in Settings › Accounts), and with Gravatar on, an account whose provider has no photo shows the Gravatar of its own address. Clicking an account's picture in Settings › Accounts sets a picture of your own for it (a PNG, JPEG, GIF or WebP of at most 1 MB), kept encrypted on this Mac and sent nowhere; the × that replaces the provider's badge when a chosen picture is hovered brings the provider's back.
- **Your own mail shows your picture.** In the list, search and the conversation, mail you wrote (Sent, Drafts, what waits to be sent, your replies in a thread) wears your account's picture, from what is on this Mac. Mail that arrives claiming to be from you wears it only once it passed DMARC.
- **Find all mail with someone.** As you type a name in search, People offers up to three people: from Apple Contacts first while it is on, then people you write with, learnt from your mail. Picking one finds everything exchanged with them: what they sent, and what was sent to them or copied to them, on every kind of account. The search word is `with:` and an address, which can also be typed. Thanks, [slukedev](https://github.com/slukedev).
- **Apple Contacts.** Settings › Privacy & Security › Apple Contacts, off until you turn it on: turning it on asks macOS for permission to read your contacts. While it is on, the composer suggests the people in your contacts first, with the name saved there, search offers them in People, and their photo shows as a profile picture (a new source, Apple Contacts, first in Settings › Appearance › Profile Pictures) on mail that passed DMARC. The photo on your own card is an account's picture when the provider has none, before Gravatar. Contacts are read on this Mac, never sent anywhere, and read again when they change; what Nimbra keeps from them is encrypted like your mail and deleted when you turn the switch off, take the permission away, choose Clear mail kept on this Mac in Privacy & Security or sign out of your last account. If they could not be read, or macOS was told no, the row says so, with Try Again or Open System Settings. Thanks, [slukedev](https://github.com/slukedev).
- **See all results.** When a search finds more than the search panel shows, its last row says how many there are, "See all N results" ("about N" when the server can only estimate), and opens them all.

### Changed
- **A kept draft closes without asking.** Closing a draft you opened from Drafts, or one you already saved, saves it as it is, without asking to save or discard again. A new message you never chose to keep still asks; a draft is deleted with its Discard button or from Drafts.
- **Drafts show what you wrote.** A draft opened in Drafts shows only your own text, without the message it quotes; the quote is still there when you edit or send it.
- **Settings, tidied.** Apple Contacts is in Privacy & Security, Update automatically in General and Mark as read in Reading; keeping and clearing mail on this Mac sit together under Mail on this Mac. The default account is now Settings › Composing › Send new messages from, in place of Default and Make default in Accounts, an account's picture is changed by clicking it, and accounts are switched from the sidebar only.

### Fixed
- **Windows open where you are.** Settings, Keyboard Shortcuts, a message's own window and a composer moved to a window open over the main window, on its screen, and stay clear of the menu bar and the Dock, instead of on the main display.
- **Opening a search result no longer quits Nimbra.** A result from the search panel that the full results did not list, opened while they were still empty, closed the app; it now opens at the top of the results.
- **The loading line finishes its pass.** When something has loaded, the bar runs on out past the right edge before the line goes, instead of fading out halfway across, and a redraw no longer sends it back to the start.
- **Search no longer waits for the slowest account.** With several accounts, the search panel and All results show what has come within a second, newest first, and put each slower account's results in at their dates as they arrive. At the top of the results the new ones simply appear; scrolled down, the rows you are reading stay where they are. The loading line runs until the last account has answered.
- **The search panel no longer flashes while typing.** The last results stay until the new search has enough to fill the panel or everything has answered, instead of the panel emptying between letters.
- **Long subjects and previews end in "…".** In the search panel they no longer stop mid-letter at the edge.
- **Done works in every mailbox.** In All Mail, Starred, Important, Sent, a label or search results, Done archives a conversation that is still in its inbox, in its own account, and it stays listed there; the row's ✓ and its menu offer it too. A conversation that is done already says so instead of nothing happening.
- **The arrow keys keep the space at the ends of the results.** Moving to the first or last result in the search panel leaves the same space above and below it as when the panel opens, however fast the keys are pressed.
- **A snoozed conversation opens when you click its notification.** It shows in its inbox the moment it comes back, so the notification opens it even before the server lists it, and from All inboxes or a Split Inbox tab that holds it you stay where you are instead of being sent to the Inbox.
- **A snoozed conversation shows again when it comes back.** One snoozed from the inbox no longer stays hidden in the list after its time, until the app was opened again.
- **Another account's snooze comes back on time.** It appears in All inboxes and in the unread counts as soon as it wakes, not one check later.
- **Snoozes from All inboxes always show in Snoozed.** A conversation snoozed there before its account had finished opening is listed in Snoozed and Reminders, where it can be cancelled, and moves to its own account once that has opened. Ones filed with the wrong account before are moved at launch.
- **Accounts with the same conversation no longer mix up snoozes.** When two mail accounts both have a message, snoozing, a reply ending a snooze and opening from a notification act on the right account's copy.
- **Snooze has Undo everywhere.** Snoozing from All Mail, Starred, a label or search results offers Undo, which cancels the snooze and puts the conversation back in its inbox, and the inbox's unread count goes down at once.
- **Reminders updates when one comes back.** A reminder or snooze that wakes leaves Reminders and Snoozed right away.
- **Snooze in a conversation's own window.** Its toolbar has Snooze next to Done, and H, ⌘K and Message › Snooze… work there too.
- **"Remind me if no reply" no longer sticks.** Each time the Snooze menu opens it starts as a plain snooze.
- **A snooze that cannot come back waits before trying again.** While offline or refused by the server it tries again later and later, up to every 10 minutes, instead of every 20 seconds.
- **Signing out finishes cleanly.** The account's mail kept on this Mac is closed once its last writes are done, before its files are removed, so signing out no longer risks writing into a removed store, and quitting right after no longer risks a crash. It happens in the background, so the window never waits for it.

## [0.1.13] - 2026-11-29

### New
- **Your mail, kept on this Mac.** Every mailbox opens from an encrypted store on this Mac, at once and offline too, with no limit of a few hundred threads: scrolling reads it, and asks the server only past what it holds, so loading more goes on where it left off after a restart. What changes elsewhere (read, starred, moved, labelled or deleted on another device) changes every mailbox here at the next check. A conversation opened once opens again without the network, and search finds kept mail offline before the server answers.
- **Keep mail on this Mac for.** A new row in Settings › Privacy & Security chooses how far back mail is kept: 3 months, 6 months, 1 year (the default), 2 years, 5 years or everything. Older mail fills in quietly in the background, paused while a page loads or a message is sent, and the row says how far it has come. Mail older than the window and the messages of conversations not opened for a while (past 1 GB) are let go each day; signing out removes it all.
- **Preview what you attach.** Each attachment in the composer has an eye that opens it in Quick Look, and a × that takes it off (only the × does now, not a click anywhere on it). A file carried over from a forward or a draft is downloaded first.
- **Attachments sit above Send.** They moved to a row at the bottom of the composer, the last thing seen before sending. More than one line of them folds to the first, with an arrow to open the rest, on the same curve as a conversation's messages; open, the row stops at three and a half lines and scrolls, its edges fading into the composer, so the message and Send always keep their room.
- **Paste without formatting.** ⇧⌘V or ⌥⇧⌘V pastes only the text in the message and in a signature. It can be changed in Settings › Shortcuts, and the ? sheet lists it.
- **Hide Cc and Bcc again.** An arrow on the line between them folds the two fields away while both are empty.
- **Attachments look like what they are.** In the reading pane each one has an icon and colour for its kind: red for PDFs, green for spreadsheets, blue for documents, and pictures, video, audio, slides, archives, invites and code their own. Its name stays on one line, with the whole of it on hover, and saving it has a download icon.
- **Where a search result lives.** Search results show the mailbox each one is in (Inbox, Done, Sent, Drafts, Spam, Trash), so a match in the trash is not mistaken for one in the inbox.
- **Searching shows its progress.** While the search panel asks the server, the loading line the list and the reader have glides along the line under the accounts.
- **From with one account.** The composer shows who a message is from even with a single account, as an address without a menu.
- **Load images for one email.** With Load remote images off, an email in its own formatting has the same Load images button as the reader view: it shows that conversation's images, in the main window or in its own window, and the next one starts held back again.
- **More in a conversation's own window.** Its toolbar has Star, Label, Move to and More, as the main window's does. Done, Trash and Star work there even while the main window shows another mailbox.

### Fixed
- **Scrolling keeps ahead of the list.** The next page of a mailbox starts loading two and a half screens before its end, and one page stays ready below what you see, so a steady scroll no longer stops at the bottom to wait. Measured on a real Gmail account: a page that used to take 2.7 to 3.0 seconds now comes from the store in a few milliseconds, or in 0.24 to 1.3 seconds from the server past what is kept, and it is usually there before you reach it. A check for new mail running in the background no longer holds the next page back.
- **A conversation in its own window reads as in the reading pane.** Earlier messages fold to their lines and open again with the same motion, each open message has its own Reply, Reply all and Forward, and the text, emails and attachments sit as they do in the pane.
- **Typing scrolls a line at a time.** Pressing Return near the bottom of a long message no longer jumps the page half a screen every few lines.
- **The link field opens where you write.** In an empty message it opens at the top, not down by the signature, and its shadow is softer in light mode.
- **No flash in the composer.** The message area no longer shows a light strip for a moment when it is resized.
- **The loading screen matches the list.** All and Unread show while mail loads as they do once it has, with their icons.
- **Edit draft sits evenly.** The button has the same space on either side in the toolbar.
- **The sidebar's top lines up.** Reload ends in line with the search field, and the search field starts on the line under the toolbars beside it.
- **The open mailbox stands out.** Its row in the sidebar has the accent's tint, with its icon and count in the accent; account counts are plain numbers in line with the others.
- **Done has no count.** What is done needs nothing more from you.
- **Toolbars keep their edges.** The reading toolbar and a conversation's own window drop their actions' words as soon as they no longer fit, so the last icon never touches the edge.
- **Subjects in Geist.** An open email's subject is set in Geist semibold, on screen and on the printed page, in lines that use more of the width, with as much space under it as over it and Unsubscribe centred beside it. Emails that choose no font of their own show in Geist too.
- **Actions in a conversation's own window find it.** A conversation from the first Google account, opened in its own window while another account is shown, no longer says it is not in the open mailbox when you star, label, move or open its menu.
- **Confirmations fit their message.** A dialog such as Delete label is wide enough for its sentence on one line.

## [0.1.12] - 2026-11-28

### New
- **Print a conversation or one message.** The ⋯ menu and the File menu have Print conversation (⌘P), every message oldest first, and Print this message (⇧⌘P), the one you are reading with its full headers; a thread of one message just has Print. The page is new too: the subject in Instrument Serif, a compact header for each message with its sender, recipients and date, attachments by name and size, always light. Emails in their original formatting keep their own design, and their styles no longer spill over the headers or the other emails. The print panel opens once the page has loaded, instead of after a fixed wait, and the paper gets proper margins.

### Fixed
- **Menus keep the window in front.** Opening a menu (Label, Move to, ⋯, a right-click) no longer dims the window's traffic lights as if another app had come forward; the menu still takes the arrow keys, Return and Esc.
- **Menus open under their button.** Label, Move to and ⋯ open right under the button that opened them, wherever the toolbar puts it and however narrow the window, in a message's own window too.

## [0.1.11] - 2026-11-28

### New
- **Signatures, tidier.** In Settings › Composing the signatures sit on one line that scrolls sideways, New signature first in the accent; the name has a small label with a full-width field under it, and Make default and Delete sit beside Text, HTML and Preview.
- **Drag the chips.** The signature chips and the search panel's accounts scroll with a click and drag too, for a mouse without a sideways wheel; a drag never picks the chip it lets go on.
- **Change any shortcut.** Settings › Shortcuts lists every key in the app, with a search to find an action by name, and any of them can be changed: click an action's keys and type the new one (a plain letter waits a moment for a second, for keys like G then I). A key another action has asks "Replace?" first, so no key ever does two things; Reset (↺) puts a row's own keys back, and Reset all shortcuts, after asking, all of them. The ? sheet, the menu bar, tooltips and the message editor's formatting follow. Quit, copy, zoom, Escape and switching account stay as they are.
- **Gmail with an app password.** Add account takes a Gmail or Google Workspace address with an app password too, over IMAP and SMTP, from the same form as any other address. Continue with Google is still the way in. When Google wants an app password rather than the account's own password, Nimbra says so, and Sign in again asks for a new one when the old one is revoked. Thanks, [slukedev](https://github.com/slukedev).
- **Pick the accounts to search.** With several accounts, the search panel has a chip for All accounts and one for each account, under the field: click one, or press Tab and Shift-Tab, to search there. It starts on All accounts in All inboxes and on the account shown elsewhere, and a search kept open remembers its own.
- **Search every account.** A search from All inboxes, or any of every account's mailboxes, looks in every account at once and lists what it finds newest first, loading more from each as you scroll; the search panel's suggestions come from every account too. A search from one account's mailbox stays in that account, and Esc from a search of every account goes back to All inboxes. On IMAP accounts, Gmail's own words like `label:` and `category:` are left out of the search rather than finding nothing; a Gmail account added with an app password keeps them, as Gmail searches it.

### Fixed
- **Sideways scrolling stays sideways.** Swiping along the signature chips or the search panel's accounts no longer nudges the page up and down.
- **Delete a label from All inboxes.** A label under All inboxes can be deleted with a right-click, as in one account: when more than one account has it, Nimbra asks which ones to remove it from. The question says what happens to the mail too, since on a server of its own (not Gmail's) a label is a folder and its mail goes with it.
- **Typing after clicking in an email.** After a click in an email shown in its own formatting, the search panel, the composer's fields and the other text fields took no typing until Nimbra was opened again: the email kept the keyboard. Now the email gives it back as soon as anything else in the window takes it.
- **A blinking cursor.** The cursor in every text field (search, the composer's To and Subject, signature names, Settings › Accounts and the rest) blinks as it does across macOS, holding still while you type or move it.
- **Adding an address twice.** Adding an address that's already in Nimbra is refused, instead of replacing that account's sign-in. Thanks, [slukedev](https://github.com/slukedev).
- **The Add account form and the keyboard.** Escape closes the form in Settings too, typing while it checks starts over, and after a refused password the keyboard is back in the password field, ready to type over it. Thanks, [slukedev](https://github.com/slukedev).

## [0.1.10] - 2026-11-28

### New
- **Newest message first.** Settings › Appearance can show a conversation with its latest message at the top and the older ones under it, in the reader and in a message's own window.
- **Subject on its own line.** The message list gives the subject and the start of the email a line each, the avatar staying in the middle of the sender's line and the subject's. On by default; Settings › Appearance puts them side by side again.
- **The desktop behind the glass.** The sidebar's glass shows the desktop picture, blurred, where the window is on screen, rather than the windows behind it.
- **Fold the latest message too.** In a conversation, the latest message folds to its line and opens again like the earlier ones, with the same animation, from its header or its line. Each foldable message has an arrow after its time that turns as it opens and folds. A conversation always opens on its latest message, and a single email does not fold.
- **Emails you have read open at once.** The emails of the last few conversations you left stay ready, and the ones just above and below the open conversation are prepared ahead, so going back or pressing J and K shows them straight away. An email shows as soon as its text is laid out, without waiting for its images.
- **Nimbra opens where you left it.** The account and mailbox you were in when you quit (All inboxes, Sent, a label, any of them) are open again when you come back, rather than the account's Inbox. A notification you click still opens its message, and a search is not kept.
- **Drafts in Drafts at once.** A draft saved with ⌘S, or kept as its composer closes, shows in Drafts straight away: an existing draft's row is brought up to date, and a new one gets a row of its own, made from the composer, until Drafts is listed again. Edit draft on that row brings its composer back.
- **Edit draft opens at once.** A draft is fetched as its row is opened in Drafts, so Edit draft opens the composer straight away; pressed while it is still on its way, it waits for it, with the loading line under the toolbar, rather than fetching it again.

### Fixed
- **Hover with another app in front.** Rows, buttons and the pointer follow the mouse over Nimbra's windows when another app is in front, rather than only after a first click.
- **Calmer tooltips.** A tooltip casts a close, faint shadow rather than a wide one that looked like a smudge on the dark theme.
- **The glass keeps up with the window.** While the window is moved, the desktop picture behind the sidebar follows it frame by frame, rather than catching up once the move is over.
- **Menus fit their items.** A menu grows to its longest item, so Send later's "Monday morning" time (and any long name) is no longer cut off.
- **Untitled drafts.** A draft without a subject shows "Untitled", and one without recipients "Draft" (with no initials made up for it), in the list and the reader, rather than nothing or "Unknown sender"; mail without a sender shows "Unknown sender". The reader names who a message is from, "Me" for one of your accounts, rather than the draft's or sent message's recipient.
- **A draft opens to be written.** Double-clicking a draft (or pressing O on it) opens it in the composer, in a window of its own, rather than in a window to read it.
- **A conversation in order.** Its messages read oldest first and the latest last; the earlier ones showed newest first above the latest.
- **The filters as the toolbar's actions.** All and Unread are an icon and a word, as Done and Compose are, the one in use with the pressed look, which slides to the other.
- **A message's own window opens whole.** It shows once its emails are drawn, as the main window shows an email, rather than with empty space that fills in and moves; each email shows as soon as its text is laid out, with the same loading line under its toolbar. A window whose conversation's content is not on this Mac fetches it, rather than waiting for the main window, and its loading line stops if that fails.
- **Room around the address details.** Opened, the card with a message's From, To and Date has as much space over and under it as at its side.
- **Smooth folding over emails.** Opening or folding a message above an email no longer makes that email jump ahead of its header and flash: while the conversation moves, a picture of the email moves with the rest of it.
- **A calmer loading line.** While a message loads, the reader shows the same thin line under its toolbar as the list does when it checks for mail, instead of a spinner. Both lines wait a moment before showing, so a quick load does not flicker them, stay a moment once shown, and fade in and out.
- **Times as your Mac shows them.** Times and dates in the list, the reader, Snooze and Send later follow your Mac's 12- or 24-hour clock, language, region and time zone, as Mail does, rather than always a 24-hour clock in English. Mail from the last 24 hours shows its time, as Gmail does, rather than the day it came.
- **Gmail mail dated as Gmail shows it.** A message shows the time its sender sent it, as Gmail does, rather than when Gmail took it in, which for newsletters could be most of an hour apart.
- **No more stray "…" in previews.** A newsletter that pads its preview with invisible characters (or with invisible joiners between spaces) no longer leaves a long blank gap ending in "…" in the list and in a conversation's folded messages. Each mailbox loads its first page again once, so previews already on this Mac are cleaned too.
- **Labels and folders in All inboxes.** A conversation from any account can be labelled, moved to a label or folder, or have a label taken off, without opening its account first. The Label and Move to menus list the labels of the conversation's own account, and New label… makes it there. Conversations picked from several accounts at once are asked to be from one, as a label is one account's.
- **Open in Gmail from All inboxes.** It is offered for a conversation from a Gmail account, whichever account is shown, and no longer for one from another provider. From a row's menu it opens in that account's Gmail too, rather than the browser's first one.
- **Undo takes the label off at once.** Undoing a block, or a move to a label or folder, no longer shows the conversation back in its mailbox with that label still on it for a while.
- **Block a sender from All inboxes.** Blocking a conversation from another account no longer asks you to open that account first: the sender is blocked in the conversation's own account, the conversation goes to that account's Blocked label (made if it has none), and Undo unblocks them there again.
- **An email no longer flashes in the window's corner.** A message's email could show as a small square at the top left, over the sidebar, while its conversation was still loading; it now shows only once it is in its place in the reader.
- **Primary buttons take the first click.** Edit draft, Send and the other primary buttons no longer miss a click made as the pointer arrives on them.
- **A new message from the account shown.** Compose writes from the account on screen; the default account is only for All inboxes and the other views of every account.
- **A quieter composer edge.** The composer and its "Save this draft?" sheet have the app's usual border rather than the strong one.
- **"No content" for an empty message.** A message with nothing in it says so in the reader rather than showing a blank.
- **Gone is gone.** A message trashed, deleted forever or discarded here that the server has already removed stays removed, rather than coming back with an error.
- **A discarded draft leaves Drafts at once.** Its row goes as it is discarded, and Undo puts it back. Trashing the row of a draft just written here deletes that draft.
- **The whole composer dims.** "Save this draft?" dims the composer's border too, rather than leaving it bright around the dimmed composer.
- **No suggestions over "Save this draft?".** Address suggestions close as the sheet opens and stay hidden while it is up.
- **Fast scrolling at the top.** Scrolling up quickly at the top of the list no longer leaves rows (or the whole list) blank while the scroll settles.
- **A discarded draft leaves Drafts, whatever its composer knew.** Discarding from "Save this draft?" hides the draft's row at once, even when the composer had lost track of which row it was.
- **A discarded draft stays gone.** Its row stays hidden while Drafts is listed again during the undo delay, and until Gmail no longer lists it.
- **A saved draft shows once.** The row shown for a new draft as it is saved gives way to Gmail's own when Drafts lists it, and a draft Gmail already lists is brought up to date rather than shown twice.

## [0.1.9] - 2026-11-28

### Changed
- **Pop-ups centre on the mail.** With the sidebar fixed, the Undo and sending pill, notices and the update's card sit in the middle of the mail, right of the sidebar; with the sidebar hiding, in the middle of the window as before.
- **New mail is there when it is announced.** A thread that arrives goes into the Inbox and All inboxes, with its message, before its notification shows, so clicking the notification opens it at once.
- **Every account's mailboxes open at once.** All inboxes, and every account's Sent, Trash, Drafts and the rest, open from what each account keeps on this Mac and are brought up to date behind it, rather than waiting on every account. Switching accounts no longer forgets them either.
- **What's new, in the sidebar.** After an update, Nimbra no longer opens the release notes in the browser: a card above Settings says it just updated and links to the changelog. It stays until it is opened or dismissed with its X, and after another update it links to the newest notes.
- **A Help menu.** Report a Problem… (⌥⇧⌘I) opens a new issue on GitHub, with Nimbra's and macOS's versions filled in; Keyboard Shortcuts opens the shortcuts window; Release Notes opens this version's notes.
- **Keyboard shortcuts in a window of their own.** `?` opens them in a window like Settings, which stays open beside the mail until it is closed; pressed again, it brings that window forward.

### Fixed
- **Rounded corners on the search panel.** Its footer (and the command palette's) no longer shows square corners past the panel's rounded ones.

## [0.1.8] - 2026-11-27

### Changed
- **The list keeps its width.** Dragged wider or narrower, it opens at that width next time, and double-clicking its edge puts it back to its first width (as the sidebar's edge does), rather than closing the list.
- **Changes show everywhere at once.** A thread you star is in Starred straight away, and one you archive, move to Trash or Spam, or label is in that mailbox (and gone from the one it left) without waiting for the next check. Its star and read state follow it into the other mailboxes, and Sent is listed again right after a message goes.
- **Search by Cc and Bcc.** The search tips show `cc:` and `bcc:`, and IMAP accounts now understand them too, with `has:attachment` and `newer_than:` (or `older_than:`) days, weeks, months or years.
- **Pop-ups come and go smoothly.** The Undo and sending pill, notices and the update's card rise into place as they fade in, and sink back as they fade out; menus fade. They stay with Nimbra's window: they move with it, and go behind other apps' windows when Nimbra is not in front.
- **Check for Updates** answers at once: the update's card says "Checking for updates…" and fades, in place, into the download's progress or "Already up to date" with a green check.

### Fixed
- **Reply all keeps Cc and Bcc.** Who was on Cc goes on Cc again, and on a message you sent with Gmail, who was on Bcc goes on Bcc; they used to all go on To.
- **Long addresses in a message's details** end in "…" when there is no room for them, rather than running out of their chip.
- **Pop-ups on a second screen.** Menus, notices, address suggestions and tooltips open on the screen Nimbra's window is on, in the right place and at that screen's size, rather than on the main screen.

## [0.1.7] - 2026-11-27

### New
- **The whole conversation in its original formatting.** The original view showed only the latest email of a thread. It now shows the conversation as the reader does: earlier messages fold to a line and open in place, several at once, with a smooth animation that leaves the sender where it was. Each email shows in its own HTML at the pane's full width and as tall as it is, so the conversation scrolls as one, and a message with no HTML shows its text. Threads kept from before are downloaded again when opened, so their earlier emails have their HTML too.
- **Reply from another account.** A reply shows From like a new message, with your accounts to choose from. It goes from the conversation's account unless you change it; from another account it is still a reply for whoever gets it (it answers their message), and changing back puts it in the conversation again.

### Changed
- **Reply all in the toolbar.** Reply all sits beside Reply, as an icon with Forward after it, in the main window and in a message's own window; it is no longer in More actions. Both show their name when you point at them.
- **Message details.** The addresses and date in a message's details sit evenly spaced, and each shows its copy button only as you point at it, making room for it without moving to another line or past the card.
- **Opening a folded message.** Its header takes the place of its line, so the sender no longer shows twice; a click on the header folds it again. This is in the reader too.

### Fixed
- **Replying to your own message.** Reply on a message you sent goes to the people you sent it to (Reply all adds those on Cc), not back to you.
- **Restart from the update card.** The card that says an update is ready no longer flickers, and its Restart button works on the first click. It used to close and reopen whenever one of Nimbra's own windows took the keyboard, which could swallow the click.

## [0.1.6] - 2026-11-27

### New
- **Brand logos.** Mail from a company that publishes its logo (BIMI), such as PayPal, Apple or LinkedIn, shows that logo instead of initials, but only when the message passed the sender's email authentication (DMARC) and the company enforces it. The logo is looked up once per company and kept on your Mac.
- **Interface size.** Settings › Appearance › Interface size draws everything in Nimbra's windows at 90%, 100%, 110% or 125%: text, icons, rows and spacing. ⌘+ and ⌘- step through the sizes and ⌘0 goes back to 100%; they're in the View menu too.

### Changed
- **Sending, in one place.** The Sending pill shows a bar filling for as long as Undo can still stop the message, stays until it's sent, then says "Sent" and goes by itself, instead of a second notice.
- **Checking for mail.** The bar under the list's header runs from edge to edge.
- **Mail text size reaches all your mail.** Settings › Appearance › Mail text size now sizes the message list and folded messages too, and emails shown in their original formatting, not only the reader's text. There's a new Extra large step.
- **Settings at the bottom of the sidebar.** The whole row (your profile, its name and a gear) opens Settings. The light and dark switch that was there moved to Settings › Appearance, and ⌘⇧L still switches.

### Fixed
- **Long recipient lists.** In a message's header, a long "to" line now shortens to fit instead of running under the reply buttons.
- **Even spacing between folded messages.** In a thread, the last of the folded earlier messages had extra room under it; every one now sits evenly between its lines.
- **Make default after an update.** After Nimbra updated itself, Settings › General could not make it the default mail app, and macOS ran it from a hidden temporary copy. Updates now install as a normal app in Applications.

## [0.1.5] - 2026-11-27

### New
- **Every mailbox across your accounts.** Under All inboxes, Sent, Drafts, Trash, Starred and the rest of Mailbox show every account's mail together, newest first, and Labels lists every account's labels by name. All inboxes stays selected while you move between them; open an account to see its own, Split Inbox included.
- **Address suggestions from all your mail.** To, Cc and Bcc now suggest anyone you've written to or heard from, on every account, by name, address or domain, with the people you write to first. Nimbra learns them from the mail you read and send, and once from the headers of your newest sent and received mail, read slowly in the background. They stay encrypted on your Mac.
- **Check for mail every 10 seconds.** A new choice in Settings › General, for when you want Gmail mail sooner. Every 30 seconds is still the default.

### Changed
- **Sign out of an account.** Settings › Accounts has a sign-out button on each account where the trash can was. It does the same: Nimbra signs out and deletes that account's mail from this Mac.

### Fixed
- **Acting on another account's mail.** Deleting forever, opening a draft and Open in Gmail now use the account the email belongs to, and its rows no longer show the labels of the account you had open.
- **Buttons in dark emails.** A light button in an email that's already dark (like Vercel's) stays as the sender made it, instead of turning dark with unreadable text.
- **Emails built with modern colours.** Dark mode now reads the newer colour formats many emails use, so their text and boxes are darkened properly instead of showing as white bars.

## [0.1.4] - 2026-11-26

### New
- **Watch an update come in.** When a new version is found, a card at the bottom of the window shows it downloading with a progress bar, then while it's checked. Once it's ready, the same card says so, with a Restart button.
- **What's new, after each update.** The first time a new version opens, its release notes open in your browser. Only once, and never on a fresh install.

### Changed
- **Pick From with photos.** The composer's From shows the account's profile photo, and its menu lists each account with its photo and a check on the one you're sending from, like Settings › Composing.
- **A tidier composer header.** From has a line under it like the other fields, and the buttons beside it sit level with it and line up with Cc Bcc.

## [0.1.3] - 2026-11-26

### New
- **Finds more mail servers on its own.** When a domain publishes nothing, Nimbra now tries the usual names itself (mail., then imap. and smtp. of the domain), so most cPanel and shared hosting accounts need no typing. It only counts a server whose certificate is valid for that name, and sends no password while looking.
- **Clear a search in one click.** While a search is on, the sidebar's search box shows ✕ to end it, and the search panel has ✕ to empty what you typed.

### Fixed
- **The shortcuts table's corners.** Its header no longer shows past the table's rounded border.

## [0.1.2] - 2026-11-26

### New
- **Signatures for each account.** Make as many as you like in Settings › Composing, as formatted text or HTML with links and images, and pick one (or none) from the handle above it while you write. Images in a signature (a logo, say) show while you write and in the Preview: Nimbra downloads each one once, over https only, and keeps it on your Mac.
- **Check for Updates.** In the Nimbra menu, and in Settings › About with the update's status and a Restart button once one is ready.
- **A clearer reading toolbar.** Done, Snooze, Reply and Forward as words on the left; star, label, move, trash and more on the right. Reply all and Show original are in the more menu (and A and V). A message in its own window has the same look.
- **A new thought every day.** Inbox Zero has 365 lines now, one for each day of the year: some quiet, some silly, and some famous quotes, with their authors set apart below them.
- **A sound of its own.** New mail, snoozes coming back and reminders now play Nimbra's own chime instead of the system's (it is kept in your Sounds folder, where macOS looks for notification sounds).
- **Arrange the sidebar.** Drag accounts, Split Inbox, Mailbox and labels into the order you like, each within its own section; right-click a mailbox to hide it, or to reset its section. A "hidden" row shows them again.
- **A hello on the first launch.** The welcome screen says hello as it comes in, once, the very first time Nimbra opens.
- **Hear the notification sound.** A play button next to "Play a sound" in Settings › Notifications.

### Changed
- **A calmer list and toolbar.** Compose is a plain toolbar action, the list's top bar has a line under it, the rows line up with the bar above them, and a thread's two lines have a little more room. The view switch in the more menu reads "Switch to reader view" or "Switch to original", and an email's original view lines up with the toolbar.
- **The sample mail shows only what Nimbra really does.** Its made-up stats, meeting card and streak are gone.
- **Clearer sign-in errors.** When adding an account fails, the reason shows in a callout that opens smoothly instead of making the sheet jump.
- **Tidier email headers.** Long sender addresses end in "…" instead of being cut off, the reply icons sit closer together, labels line up with the sender's name, and the original view has the same room below the sender as beside it.
- **Theme previews fit any window.** Settings › Appearance shows System, Light and Dark as three equal previews that resize with the window.
- **About is simpler.** Check for updates and Visit website; the shortcuts are in Settings › Shortcuts and on ?.

## [0.1.1] - 2026-11-26

Still an alpha. Thanks for trying it.

### New
- **Automatic updates.** Nimbra checks for a new version every few hours, downloads it in the background, and offers a restart. Every update is checked first: its checksum, Nimbra's own Developer ID signature, and Apple's notarization. Turn it off in Settings › Privacy & Security. From this version on, you won't need to download Nimbra again.
- **A proper welcome.** The first screen, before any account is added, shows the Nimbra icon over a softly breathing glow and comes in part by part (still, if you've asked macOS to reduce motion).
- **Clearer accounts in Settings.** Each account shows where its mail comes from (Gmail, Microsoft or another server) as a badge on its photo, Default and Shown now as labels by the address, and quieter Switch to, Make default and Remove buttons.
- **Default mail app, at a glance.** Settings shows a green badge when Nimbra is the app that opens email links.

### Fixed
- **No unread count on an empty inbox.** The Dock badge and the sidebar now count what the inbox actually shows, so an inbox at zero no longer shows a number.
- **Honest sign-in text.** The Connect your inbox screen now says that deleting mail forever asks Google for permission first, instead of saying Nimbra can't delete anything permanently.

## [0.1.0] - 2026-11-26

The first release, as an alpha: things will change, and some will break. Please report what you find.

Google hasn't finished verifying Nimbra yet, so signing in with Google shows a "Google hasn't verified this app" screen first: choose **Advanced**, then **Go to Nimbra**. Until the verification is done, Google lets 100 people sign in.

### New
- **A native Mac email client, written in Rust and drawn on the GPU.** It opens straight into your mail from an encrypted store on your Mac and refreshes in the background.
- **Gmail, IMAP and Microsoft accounts,** several at once, with All inboxes merged newest first. Drag them into the order you like in Settings › Accounts, and remove any of them there.
- **One key for everything:** E done, H snooze, R reply, S star, / search, Z undo, and ? for every shortcut.
- **Split inbox:** Important, Team, Calendar, Newsletters and Other.
- **Snooze and reminders:** quick times or any day and time, and “Only if nobody replies” for reminders.
- **Block senders:** their mail goes straight to Blocked and never notifies, using the same label as Spark.
- **A formatted editor** with address suggestions that float under the field, attachments, drafts that save themselves, undo send and send later.
- **Works offline:** archive, star, read and send, and Nimbra catches up once it's back online.
- **Light and dark,** with emails darkened to match, and an app icon in every macOS appearance.
- **At home on the Mac.** Email links open a new message in Nimbra once it's the default mail app (Settings › General). Notifications can archive or mark as read without bringing Nimbra forward, the Dock menu opens a new message or a mailbox, and its badge counts unread mail. Mail is checked as soon as the Mac wakes or is back online, light and dark follow the Mac as it switches, and the window opens where you left it. The list, mailbox switches and saving run off the main thread, so Nimbra stays quick. Thanks, [slukedev](https://github.com/slukedev).
- **Private by default:** sign-ins in the Keychain, mail encrypted on disk, email shown with scripts off, and two anonymous usage counts you can turn off.
