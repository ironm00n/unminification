use crate::{ident_eq, TransformWebpackVisitor};
use swc_core::ecma::ast::*;

pub(crate) mod helpers;
pub(crate) mod macros;
pub(crate) mod map_module_name;

#[macro_export]
macro_rules! add_to_rename_self {
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident) => {
		if $self.rename.try_lock().unwrap().contains_key(&$to_rename.to_id()) {
			if $self.rename.try_lock().unwrap().get(&$to_rename.to_id()).unwrap().to_string() != $new_name.to_string() {
				tracing::warn!(
					"\x1b[93m[{}] already renamed {} to {} (tried {})\x1b[0m",
					$thing,
					$to_rename.sym.to_string(),
					$self.rename.try_lock().unwrap().get(&$to_rename.to_id()).unwrap().to_string(),
					swc_core::ecma::atoms::JsWord::from($new_name.clone())
				);
			}
		} else {
			add_to_rename_self!($self, $thing, $to_rename, $new_name, true);
		}
	};

	// ignore check
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident, true) => {
		tracing::info!("[{}] renaming {} to {}", $thing, $to_rename.sym.to_string(), swc_core::ecma::atoms::JsWord::from($new_name.clone()));

		$self.rename.try_lock().unwrap().insert($to_rename.to_id(), swc_core::ecma::atoms::JsWord::from($new_name.clone()));
	};
}

// _asyncToGenerator
// _objectSpreadProps

impl TransformWebpackVisitor {
	pub fn handle_fn_decl(&mut self, e: &mut FnDecl) {
		[
			Self::_array_like_to_array,
			Self::_class_call_check,
			Self::_define_properties,
			Self::_define_property,
			Self::_get_prototype_of,
			Self::_set_prototype_of,
			Self::_object_spread,
			Self::_async_generator_step,
			Self::_assert_this_initialized,
			Self::_create_class,
		]
		.into_iter()
		.any(|func| func(self, e));
	}

	pub fn handle_var_fn(&mut self, e: &mut VarDeclarator) {
		[Self::_typeof].into_iter().any(|func| func(self, e));
	}
}

#[inline(always)]
pub fn is_obj_set_proto(expr: &Box<Expr>) -> bool {
	is_obj_prop(expr, "setPrototypeOf")
}

#[inline(always)]
pub fn is_obj_get_proto(expr: &Box<Expr>) -> bool {
	is_obj_prop(expr, "getPrototypeOf")
}

#[inline(always)]
pub fn is_obj_prop(expr: &Box<Expr>, prop_name: &str) -> bool {
	match expr {
		box Expr::Member(MemberExpr {
			ref obj,
			prop: MemberProp::Ident(prop),
			..
		}) if is_obj(obj) && prop.sym.to_string() == prop_name => true,
		_ => false,
	}
}

#[inline(always)]
pub fn is_obj(expr: &Box<Expr>) -> bool {
	matches!(expr, box Expr::Ident(obj) if ident_eq!(obj, "Object"))
}

#[inline]
/// determines if the expression is `undefined` or `void 0`
pub fn is_undefined(expr: &Box<Expr>) -> bool {
	match expr {
		box Expr::Ident(ident) => ident_eq!(ident, "undefined"),
		box Expr::Unary(UnaryExpr {
			op: op!("void"),
			arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
			..
		}) => true,
		_ => false,
	}
}

#[inline]
/// Literals or `undefined`, `Infinity`, `NaN`, or constants from `Number` and `Math`
pub fn is_effective_literal(expr: &Box<Expr>) -> bool {
	match expr {
		box Expr::Lit(..) => true,
		box Expr::Unary(UnaryExpr {
			op: op!(unary, "-"),
			arg: box Expr::Lit(Lit::BigInt(..) | Lit::Num(..)),
			..
		}) => true,
		box Expr::Ident(ident) => is_effective_literal_ident(&ident),
		box Expr::Member(MemberExpr {
			obj: box Expr::Ident(obj_ident),
			prop: MemberProp::Ident(..),
			..
		}) => ident_eq!(obj_ident, "Number") || ident_eq!(obj_ident, "Math"),
		_ => false,
	}
}

#[inline]
pub fn is_effective_literal_ident(ident: &Ident) -> bool {
	return ident_eq!(ident, "undefined") || ident_eq!(ident, "Infinity") || ident_eq!(ident, "NaN");
}
