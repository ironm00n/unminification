#[macro_export]
/// Matches an expression that can optionally be wrapped in parentheses.
macro_rules! opt_paren {
	($match:pat_param) => {
		box Expr::Paren(ParenExpr {
			expr: $match,
			..
		}) | $match
	};
}

#[macro_export]
/// Matches an expression that can be optionally wrapped in up to 4 nested
/// parenthesis
macro_rules! opt_parens {
	($match:pat_param) => {
		box Expr::Paren(ParenExpr {
			expr: box Expr::Paren(ParenExpr {
				expr: box Expr::Paren(ParenExpr {
					expr: box Expr::Paren(ParenExpr {
						expr: $match,
						..
					}) | $match,
					..
				}) | $match,
				..
			}) | $match,
			..
		}) | $match
	};
}

#[macro_export]
macro_rules! or_call {
	($match:pat_param) => {
		box Expr::Call(CallExpr {
			callee: Callee::Expr($match),
			..
		}) | $match
	};
}

#[macro_export]
/// checks if an ident is equal to another or to a string
macro_rules! ident_eq {
	($a:ident, $b:ident) => {
		$a.to_id() == $b.to_id()
	};

	($js_word:ident, $name:literal) => {
		$js_word.sym.to_string() == $name
	};
}

#[macro_export]
/// checks if a JsWord is equal to a string
macro_rules! word_eq {
	($js_word:ident, $name:literal) => {
		$js_word.to_string() == $name
	};
}

#[macro_export]
/// matches `true` or `!0`
macro_rules! is_true {
	() => {
		Expr::Lit(Lit::Bool(Bool { value: true, .. }))
		| Expr::Unary(UnaryExpr {
			op: op!("!"),
			arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
			..
		})
	};
}

#[macro_export]
/// matches `false` or `!1`
macro_rules! is_false {
	() => {
		Expr::Lit(Lit::Bool(Bool { value: false, .. }))
			| Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: 1.0, .. })),
				..
			})
	};
}

#[macro_export]
/// matches `undefined` or `void 0`
macro_rules! is_undefined {
	() => {
		Expr::Ident(Ident { sym: swc_core::ecma::atoms::js_word!("undefined"), .. })
		| Expr::Unary(UnaryExpr {
			op: op!("void"),
			arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
			..
		})
	};
}

#[macro_export]
/// `==`, `!=`, `===`, `!==`
macro_rules! equality_ops {
	() => {
		op!("==") | op!("!=") | op!("===") | op!("!==")
	};
}

#[macro_export]
/// `>`, `>=`, `<`, `<=`
macro_rules! relational_ops {
	() => {
		op!(">") | op!(">=") | op!("<") | op!("<=")
	};
}

#[macro_export]
/// Literals or `undefined`, `Infinity`, `NaN`, or constants from `Number` and `Math`
macro_rules! effective_literals {
	() => {
		Expr::Lit(..)
		| Expr::Unary(UnaryExpr {
			op: op!(unary, "-"),
			arg: box Expr::Lit(Lit::BigInt(..) | Lit::Num(..)),
			..
		})
		| Expr::Ident(Ident {
			sym: swc_core::ecma::atoms::js_word!("undefined") | swc_core::ecma::atoms::js_word!("Infinity") | swc_core::ecma::atoms::js_word!("NaN"),
			..
		})
		| Expr::Member(MemberExpr {
			obj: box Expr::Ident(Ident { sym: swc_core::ecma::atoms::js_word!("Number") | swc_core::ecma::atoms::js_word!("Math"), .. }),
			prop: MemberProp::Ident(..),
			..
		})
	};
}

#[macro_export]
macro_rules! dummy_true_lit {
	() => {{
		use swc_core::{common::DUMMY_SP, ecma::ast::*};

		Expr::Lit(Lit::Bool(Bool { value: true, span: DUMMY_SP }))
	}};
}
