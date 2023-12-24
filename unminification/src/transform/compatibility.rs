use super::TransformVisitor;

use swc_core::ecma::ast::*;

impl TransformVisitor {
	/// converts functions defined on objects to use the ES6 shorthand notation
	/// this might create issues since methods defined using the ES6 syntax cannot
	/// be constructed with `new`
	pub fn obj_method(&mut self, prop: &mut Prop) {
		match prop {
			Prop::KeyValue(KeyValueProp {
				key: key @ PropName::Ident(..),
				value: box Expr::Fn(FnExpr { ident: None, function }),
			}) => {
				*prop = Prop::Method(MethodProp {
					key: key.clone(),
					function: function.clone(),
				})
			}
			_ => {}
		}
	}
}
