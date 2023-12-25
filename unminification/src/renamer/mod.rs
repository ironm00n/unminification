pub(crate) mod renamer;

use std::sync::{Arc, Mutex};

use swc_core::{
	common::collections::AHashMap,
	ecma::{ast::*, atoms::JsWord},
};
use swc_ecma_transforms_base::rename::Renamer;

pub struct TransformWebpackVisitor {
	pub module: f64,
	pub rename: Arc<Mutex<AHashMap<Id, JsWord>>>,
	pub ids: Arc<Mutex<Vec<Id>>>,
}

impl Renamer for TransformWebpackVisitor {
	const MANGLE: bool = false;
	const RESET_N: bool = true;

	fn new_name_for(&self, orig: &Id, n: &mut usize) -> JsWord {
		let rename = self.rename.lock().unwrap();
		let res = match rename.get(orig) {
			Some(name) => match *n {
				0 => name.clone(),
				_ => format!("{}{}", name, n).into(),
			},
			None => match *n {
				0 => orig.0.clone(),
				_ => format!("{}{}", orig.0, n).into(),
			},
		};
		*n += 1;
		res
	}
}
