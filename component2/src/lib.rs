mod plugin2;

mod bindings {
    wit_bindgen::generate!({
        path: "../wit/world.wit",
    });

    use super::PluginSetComponent;
    export!(PluginSetComponent);
}

use bindings::test::wasmtest::infns::run_query;
use bindings::exports::test::wasmtest::pluginset as ps;

struct BasicPluginKind<T: ps::GuestPlugin> {
    name: String,
    make: fn() -> T
}

struct DynamicPlugin(Box<dyn ps::GuestPlugin>);

impl<T: ps::GuestPlugin> ps::GuestPluginKind for BasicPluginKind<T> {
    fn id(&self,) -> String {
        self.name.clone()
    }
    
    fn create(&self,) -> ps::Plugin {
        ps::Plugin::new(
            DynamicPlugin(Box::new(
                (self.make)()
            ))
        )
    }
}

struct DynamicPluginKind(Box<dyn ps::GuestPluginKind>);

impl ps::GuestPluginKind for DynamicPluginKind {
    fn id(&self) -> String {
        self.0.id()
    }

    fn create(&self) -> ps::Plugin {
        self.0.create()
    }
}

impl ps::GuestPlugin for DynamicPlugin {
    fn invoke(&self, incoming: String) -> Result<String, ps::Errno> {
        self.0.invoke(incoming)
    }
}


struct PluginSetComponent;

impl ps::Guest for PluginSetComponent {
    type Plugin = DynamicPlugin;
    type PluginKind = DynamicPluginKind;
    
    fn kinds() -> Vec<ps::PluginKind> {
        vec![
            ps::PluginKind::new(DynamicPluginKind(Box::new(BasicPluginKind {
                name: "plugin2".to_owned(),
                make: crate::plugin2::Plugin2::new
            })))
        ]
    }
}
