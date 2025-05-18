/* window.rs
 *
 * Copyright 2025 Tulip
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 * 	http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 *
 * SPDX-License-Identifier: Apache-2.0
 */

use adw::subclass::prelude::*;
use gtk::prelude::*;
use gtk::{gio, glib};

mod imp {
    use super::*;

    #[derive(Debug, Default, gtk::CompositeTemplate)]
    #[template(resource = "/io/github/tulilirockz/Mellowcreme/window.ui")]
    pub struct MellowcremeWindow {
        // Template widgets
        // #[template_child]
        // pub label: TemplateChild<gtk::Label>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for MellowcremeWindow {
        const NAME: &'static str = "MellowcremeWindow";
        type Type = super::MellowcremeWindow;
        type ParentType = adw::ApplicationWindow;

        fn class_init(klass: &mut Self::Class) {
            klass.bind_template();
        }

        fn instance_init(obj: &glib::subclass::InitializingObject<Self>) {
            obj.init_template();
        }
    }

    impl ObjectImpl for MellowcremeWindow {}
    impl WidgetImpl for MellowcremeWindow {}
    impl WindowImpl for MellowcremeWindow {}
    impl ApplicationWindowImpl for MellowcremeWindow {}
    impl AdwApplicationWindowImpl for MellowcremeWindow {}
}

glib::wrapper! {
    pub struct MellowcremeWindow(ObjectSubclass<imp::MellowcremeWindow>)
        @extends gtk::Widget, gtk::Window, gtk::ApplicationWindow, adw::ApplicationWindow,        @implements gio::ActionGroup, gio::ActionMap;
}

impl MellowcremeWindow {
    pub fn new<P: IsA<gtk::Application>>(application: &P) -> Self {
        glib::Object::builder()
            .property("application", application)
            .build()
    }
}

