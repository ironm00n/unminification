pub(crate) mod exports;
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
		if let Some(name) = rename.get(orig) {
			let res = if *n == 0 { name.clone() } else { format!("{}{}", name, n).into() };
			*n += 1;
			res
		} else {
			let res = if *n == 0 { orig.0.clone() } else { format!("{}{}", orig.0, n).into() };
			*n += 1;
			res
		}
	}
}
