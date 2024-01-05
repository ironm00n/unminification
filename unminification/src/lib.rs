#![feature(box_patterns, box_into_inner, if_let_guard, let_chains)]

// todo:
// - desequence for loop init
// - convert for loops that should be while loops into while loops
// - desequence return conditionals (test, cons, and alt)
// - separate using the value of an assignment
// - make `var a = e.a;` => `var e_a = e.a;`
// - improve renaming when a variable is just an alias (ex. var Decimal = function () ...; exports.Decimal = Decimal;)
// - restore template strings
// - `typeof foo > "u"`, `typeof foo < "u"`
// - [maybe] convert manual classes to es2015 classes
// - [maybe] restore enums using TypeScript syntax
// - [maybe] partially restore jsx/tsx syntax?

use crate::{renamer::TransformWebpackVisitor, transform::TransformVisitor};
use swc_core::{
	ecma::{
		ast::*,
		visit::{as_folder, FoldWith},
	},
	plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};

pub(crate) mod renamer;
pub(crate) mod test;
pub(crate) mod transform;
pub(crate) mod utils;

#[plugin_transform]
pub fn process_transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
	program.fold_with(&mut as_folder(TransformVisitor))
}
