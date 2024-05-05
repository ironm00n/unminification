use crate::opt_parens;
use swc_core::{
	common::DUMMY_SP,
	ecma::{
		ast::*,
		visit::{noop_visit_mut_type, VisitMut, VisitMutWith},
	},
};

pub(crate) mod compatibility;
pub(crate) mod deassignment;
pub(crate) mod decompress;
pub(crate) mod desequence;
pub(crate) mod logic;
pub(crate) mod restore_literals;
pub(crate) mod webpack_modules;

pub struct TransformVisitor;

// see https://rustdoc.swc.rs/swc_ecma_visit/trait.VisitMut.html
impl VisitMut for TransformVisitor {
	noop_visit_mut_type!();

	fn visit_mut_expr(&mut self, expr: &mut Expr) {
		self.restore_booleans(expr);
		self.restore_undefined(expr);
		self.restore_infinity(expr);
		self.restore_nan(expr);
		self.restore_safe_integer(expr);

		self.make_arrow_fn_block(expr);
		self.template_string(expr);

		expr.visit_mut_children_with(self);

		self.restore_optional_chaining(expr);
		self.restore_bin_constants(expr);
		self.restore_typeof_undefined(expr);
	}

	fn visit_mut_prop(&mut self, prop: &mut Prop) {
		self.obj_method(prop);

		prop.visit_mut_children_with(self);
	}

	fn visit_mut_module_item(&mut self, module_item: &mut ModuleItem) {
		module_item.visit_mut_children_with(self);

		self.webpack_modules(module_item);
	}

	fn visit_mut_module_items(&mut self, module_items: &mut Vec<ModuleItem>) {
		module_items.visit_mut_children_with(self);

		let mut stmts_updated = Vec::with_capacity(module_items.len());

		for module_item in module_items.drain(..) {
			match module_item {
				ModuleItem::Stmt(Stmt::Expr(ExprStmt {
					expr: opt_parens!(box Expr::Seq(SeqExpr { exprs: seq_exprs, .. })),
					..
				})) => {
					for expr in seq_exprs {
						stmts_updated.push(ModuleItem::Stmt(Stmt::Expr(ExprStmt { span: DUMMY_SP, expr })));
					}
				}
				_ => stmts_updated.push(module_item),
			}
		}

		*module_items = stmts_updated;
	}

	fn visit_mut_stmts(&mut self, stmts: &mut Vec<Stmt>) {
		stmts.visit_mut_children_with(self);

		self.desequence_stmts(stmts);
		self.deassignment_stmts(stmts);
	}

	fn visit_mut_stmt(&mut self, stmt: &mut Stmt) {
		self.convert_ternary_statement(stmt);
		self.restore_if(stmt);
		self.convert_while_loop(stmt);
		self.make_blocks(stmt);

		stmt.visit_mut_children_with(self);
	}

	fn visit_mut_function(&mut self, func: &mut Function) {
		self.default_params(func);

		func.visit_mut_children_with(self);
	}
}
