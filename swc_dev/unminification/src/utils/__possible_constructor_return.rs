use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
};

use crate::{add_to_rename_self, ident_eq, TransformWebpackVisitor};

const FN_NAME: &str = "_possibleConstructorReturn";
const PARAM_0: &str = "self";
const PARAM_1: &str = "call";

// function te(e, t) {
// 	return !t || "object" !== oe(t) && "function" != typeof t ? function(e) {
// 		if (undefined === e) throw new ReferenceError("this hasn't been initialised - super() hasn't been called");
// 		return e;
// 	}(e) : t;
// }

impl TransformWebpackVisitor<'_, '_> {
	pub fn _possible_constructor_return(&mut self, e: &mut FnDecl) -> bool {
		match e {
			FnDecl {
				ident: fn_name,
				function: box Function {
					params,
					body: Option::Some(BlockStmt { stmts, .. }),
					..
				},
				..
			} => match &mut params[..] {
				[] => {}
				_ => false,
			},
			_ => false,
		}
	}
}
