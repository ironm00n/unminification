use crate::TransformWebpackVisitor;
use swc_core::ecma::ast::*;

pub(crate) mod helpers;
pub(crate) mod macros;
pub(crate) mod map_module_name;

#[macro_export]
macro_rules! add_to_rename_self {
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident) => {
		if $self.rename.try_lock().unwrap().contains_key(&$to_rename.to_id()) {
			if $self.rename.try_lock().unwrap().get(&$to_rename.to_id()).unwrap().to_string() != $new_name.to_string() {
				if false {
					println!(
						"\x1b[93m[{}] already renamed {} to {} (tried {})\x1b[0m",
						$thing,
						$to_rename.sym.to_string(),
						$self.rename.try_lock().unwrap().get(&$to_rename.to_id()).unwrap().to_string(),
						swc_core::ecma::atoms::JsWord::from($new_name)
					);
				}
			}
		} else {
			add_to_rename_self!($self, $thing, $to_rename, $new_name, true);
		}
	};

	// ignore check
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident, true) => {
		if false {
			println!("[{}] renaming {} to {}", $thing, $to_rename.sym.to_string(), swc_core::ecma::atoms::JsWord::from($new_name));
		}

		$self.rename.try_lock().unwrap().insert($to_rename.to_id(), swc_core::ecma::atoms::JsWord::from($new_name));
	};
}

// _asyncToGenerator

// _objectSpreadProps
// _createClass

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
		]
		.into_iter()
		.any(|func| func(self, e));
	}

	pub fn handle_var_fn(&mut self, e: &mut VarDeclarator) {
		[Self::_typeof].into_iter().any(|func| func(self, e));
	}
}
