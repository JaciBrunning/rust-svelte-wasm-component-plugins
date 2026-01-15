use crate::{run_query, ps};

pub struct Plugin2 {

}

impl Plugin2 {
  pub fn new() -> Self {
    Self {}
  }
}

impl ps::GuestPlugin for Plugin2 {
    fn invoke(&self, incoming: String) -> Result<String, ps::Errno> {
      let res = run_query("Test 2");
      Ok(format!("PLUGIN2: Incoming: {incoming}, Query result: {res}"))
    }
}
