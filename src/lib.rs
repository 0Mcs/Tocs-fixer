#![allow(non_snake_case)]

use std::cell::RefCell;

use exports::sunbird::plugin::ui_handler::Event;
use sunbird::plugin::{
   log::{
      Level,
      write,
   },
   settings,
   storage,
   tweaks::{
      Held,
      take,
   },
   types::{
      Icon,
      Place,
   },
   ui::{
      Button,
      ButtonStyle,
      Component,
      Mounted,
      Node,
      Shortcut,
      add_shortcut,
      mount,
   },
};
use sunbird_sdk::{
   Slot,
   Tweak,
};

const STORED: &str = "collapsed";

#[derive(sunbird_sdk::Settings)]
#[expect(dead_code, reason = "the host reads the tweak switch itself")]
struct Options {
   #[setting(
      key = "button",
      title = "Header button",
      description = "Show or hide the channel list from the header.",
      default = true
   )]
   button:   bool,
   #[setting(
      key = "shortcut",
      title = "Ctrl+Shift+C",
      description = "Toggle the channel list with a shortcut.",
      default = true
   )]
   shortcut: bool,
   #[setting(
      key = "remember",
      title = "Stay collapsed",
      description = "Remember the state after a restart.",
      default = true
   )]
   remember: bool,
   #[setting(
      key = "rememberChannel",
      title = "Last channel per server",
      description = "Return to the channel you had open when switching servers.",
      default = true
   )]
   remember_channel: bool,
   #[setting(
      key = "pushToTalk",
      title = "Hold Alt",
      description = "Peek at the channel list while collapsed.",
      default = true
   )]
   push_to_talk: bool,
   #[setting(
      key = "channelId",
      title = "Channel ID in header",
      description = "Show the channel ID instead of its name.",
      default = false,
      tweak = ChannelIdHeader
   )]
   channel_id: bool,
}

/// The header button and the mount that keeps it drawn.
struct HeaderButton {
   node:     Node,
   _mounted: Mounted,
}

thread_local! {
   static COLLAPSED: RefCell<Option<Held>> = const { RefCell::new(None) };
   static BUTTON: RefCell<Option<HeaderButton>> = const { RefCell::new(None) };
   static SHORTCUT: RefCell<Option<Mounted>> = const { RefCell::new(None) };
}

fn look(collapsed: bool) -> Component {
   let (icon, label) = if collapsed {
      ("PanelClosed", "Show Channel List")
   } else {
      ("PanelOpen", "Hide Channel List")
   };
   Component::Button(Button {
      label:    label.to_owned(),
      icon:     Some(Icon::Mana(icon.to_owned())),
      style:    ButtonStyle::Icon,
      active:   false,
      disabled: false,
   })
}

fn collapse(on: bool, remember: bool) {
   let collapsed = COLLAPSED.with_borrow_mut(|held| {
      match (on, held.is_some()) {
         (true, false) => {
            match take(Tweak::CollapseChannels.name()) {
               Ok(taken) => *held = Some(taken),
               Err(err) => write(Level::Warn, &format!("collapse: {}", err.name())),
            }
         },
         (false, true) => *held = None,
         _ => {},
      }
      held.is_some()
   });
   BUTTON.with_borrow(|button| {
      if let Some(button) = button {
         let _ = button.node.update(&look(collapsed));
      }
   });
   let stored = if collapsed && remember { "true" } else { "false" };
   if let Err(err) = storage::set(STORED, stored) {
      write(Level::Warn, &format!("saving {STORED}: {}", err.name()));
   }
}

fn toggle() {
   let collapsed = COLLAPSED.with_borrow(Option::is_some);
   collapse(!collapsed, Options::load().remember);
}

fn sync_button(on: bool) {
   if !on {
      BUTTON.set(None);
      return;
   }
   if BUTTON.with_borrow(Option::is_some) {
      return;
   }
   let collapsed = COLLAPSED.with_borrow(Option::is_some);
   let mounted = Node::create(0, &look(collapsed))
      .and_then(|node| Ok((mount(Slot::HeaderActions.name(), &node)?, node)));
   match mounted {
      Ok((mounted, node)) => {
         BUTTON.set(Some(HeaderButton {
            node,
            _mounted: mounted,
         }));
      },
      Err(err) => write(Level::Info, &format!("no header button: {}", err.name())),
   }
}

fn sync_shortcut(on: bool) {
   if !on {
      SHORTCUT.set(None);
      return;
   }
   if SHORTCUT.with_borrow(Option::is_some) {
      return;
   }
   let shortcut = Shortcut {
      key:   "C".to_owned(),
      ctrl:  true,
      shift: true,
      alt:   false,
   };
   match add_shortcut(0, &shortcut) {
      Ok(held) => SHORTCUT.set(Some(held)),
      Err(err) => write(Level::Info, &format!("no shortcut: {}", err.name())),
   }
}

fn define_navigation_shortcuts() {
   let key = |name: &str, key: &str, ctrl: bool, shift: bool, alt: bool| settings::Shortcut {
      key: name.to_owned(),
      title: match name {
         "serverNext" => "Next server".to_owned(),
         "serverPrev" => "Previous server".to_owned(),
         "channelNext" => "Next channel".to_owned(),
         _ => "Previous channel".to_owned(),
      },
      description: None,
      default: settings::Keys {
         key: key.to_owned(),
         ctrl,
         shift,
         alt,
      },
   };
   settings::define_shortcuts(&[
      key("serverNext", "Tab", true, false, false),
      key("serverPrev", "Tab", true, true, false),
      key("channelNext", "Down", false, false, true),
      key("channelPrev", "Up", false, false, true),
   ]);
}

struct CollapseChannels;

#[sunbird_sdk::plugin(
   platform: "desktop",
   settings: Options,
   grants: [],
   description: "Tweaks that make Discord easier for the author's day to day.",
   version: "0.5.0",
   author: "@0w_d1",
   enabled: false,
)]
impl Plugin for CollapseChannels {
   async fn init() -> Result<(), String> {
      let options = Options::load();
      if options.remember && storage::get(STORED).as_deref() == Some("true") {
         collapse(true, true);
      }
      sync_button(options.button);
      sync_shortcut(options.shortcut);
      define_navigation_shortcuts();
      let _ = (options.remember_channel, options.push_to_talk);
      Ok(())
   }

   async fn setting_changed(key: OptionsKey, options: Options) {
      match key {
         OptionsKey::Button => sync_button(options.button),
         OptionsKey::Shortcut => sync_shortcut(options.shortcut),
         OptionsKey::Remember => {
            let collapsed = COLLAPSED.with_borrow(Option::is_some);
            let stored = if collapsed && options.remember { "true" } else { "false" };
            let _ = storage::set(STORED, stored);
         },
         OptionsKey::ChannelId | OptionsKey::RememberChannel | OptionsKey::PushToTalk => {},
      }
   }

   async fn ui_event(_tag: u32, event: Event, _place: Place) {
      if matches!(event, Event::Press) {
         toggle();
      }
   }
}
