#![feature(box_patterns)]

use crate::renamer::TransformWebpackVisitor;
use swc_core::{
	ecma::{
		ast::*,
		visit::{as_folder, FoldWith},
	},
	plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};
use transform::TransformVisitor;

pub(crate) mod renamer;
pub(crate) mod test;
pub(crate) mod transform;
pub(crate) mod utils;

#[plugin_transform]
pub fn process_transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
	program.fold_with(&mut as_folder(TransformVisitor))
}
