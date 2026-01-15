use crate::{run_query, ps};

pub struct Plugin1 {

}

impl Plugin1 {
  pub fn new() -> Self {
    Self {}
  }
}

impl ps::GuestPlugin for Plugin1 {
    fn invoke(&self, incoming: String) -> Result<String, ps::Errno> {
      let res = run_query("Test 1");
      Ok(format!("PLUGIN1: Incoming: {incoming}, Query result: {res}"))
    }
}
