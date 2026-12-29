use crate::ast::{BinOp, Decl, Expr, LValue, Program, Stmt, UnOp};
use std::fmt::Write as _;

pub struct CBackend {
    helpers: String,
    main_body: String,
    valof_counter: usize,
}

impl CBackend {
    pub fn new() -> Self {
        Self {
            helpers: String::new(),
            main_body: String::new(),
            valof_counter: 0,
        }
    }

    pub fn emit(mut self, program: &Program) -> String {
        for stmt in &program.stmts {
            let mut buf = String::new();
            self.write_stmt(stmt, &mut buf, 1);
            self.main_body.push_str(&buf);
        }

        let mut out = String::new();
        out.push_str("#include <stdio.h>\n#include <stdint.h>\n#include <stdlib.h>\n\n");
        out.push_str(
            "typedef int64_t bcpl_word_t;\n\
             static bcpl_word_t bcpl_vec(bcpl_word_t n) { return (bcpl_word_t)(intptr_t)calloc((size_t)(n + 1), sizeof(bcpl_word_t)); }\n\
             static void bcpl_writen(bcpl_word_t v) { printf(\"%lld\", (long long)v); }\n\
             static void bcpl_writes(bcpl_word_t v) { printf(\"%s\", (const char *)(intptr_t)v); }\n\
             static void bcpl_newline(void) { putchar('\\n'); }\n\n",
        );
        out.push_str(&self.helpers);
        out.push_str("int main(void) {\n");
        out.push_str(&self.main_body);
        out.push_str("    return 0;\n}\n");
        out
    }

    fn write_decl_group(&mut self, decls: &[Decl], out: &mut String, indent: usize) {
        let pad = "    ".repeat(indent);
        for d in decls {
            match d {
                Decl::LetVar { name, init, .. } => {
                    let e = self.emit_expr(init);
                    let _ = writeln!(out, "{pad}bcpl_word_t {name} = {e};");
                }
                Decl::LetFn { name, params, body, .. } => {
                    let sig = if params.is_empty() {
                        "void".to_string()
                    } else {
                        params.iter().map(|p| format!("bcpl_word_t {p}")).collect::<Vec<_>>().join(", ")
                    };
                    let b = self.emit_expr(body);
                    let _ = writeln!(
                        self.helpers,
                        "static bcpl_word_t {name}({sig}) {{\n    return {b};\n}}\n"
                    );
                }
                Decl::LetRoutine { name, params, body, .. } => {
                    let sig = if params.is_empty() {
                        "void".to_string()
                    } else {
                        params.iter().map(|p| format!("bcpl_word_t {p}")).collect::<Vec<_>>().join(", ")
                    };
                    let mut rbody = String::new();
                    self.write_stmt(body, &mut rbody, 1);
                    let _ = writeln!(
                        self.helpers,
                        "static void {name}({sig}) {{\n{rbody}}}\n"
                    );
                }
            }
        }
    }

    fn write_stmt(&mut self, stmt: &Stmt, out: &mut String, indent: usize) {
        let pad = "    ".repeat(indent);
        match stmt {
            Stmt::DeclGroup(decls) => self.write_decl_group(decls, out, indent),
            Stmt::Assign { target, value, .. } => {
                let v = self.emit_expr(value);
                match target {
                    LValue::Var(n, _) => {
                        let _ = writeln!(out, "{pad}{n} = {v};");
                    }
                    LValue::Deref(p, _) => {
                        let pe = self.emit_expr(p);
                        let _ = writeln!(out, "{pad}*((bcpl_word_t *)(intptr_t)({pe})) = {v};");
                    }
                    LValue::Index { base, index, .. } => {
                        let b = self.emit_expr(base);
                        let i = self.emit_expr(index);
                        let _ = writeln!(out, "{pad}((bcpl_word_t *)(intptr_t)({b}))[{i}] = {v};");
                    }
                }
            }
            Stmt::Block { stmts, .. } => {
                let _ = writeln!(out, "{pad}{{");
                for s in stmts {
                    self.write_stmt(s, out, indent + 1);
                }
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::If { cond, then_branch, .. } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}if ({c}) {{");
                self.write_stmt(then_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Unless { cond, then_branch, .. } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}if (!({c})) {{");
                self.write_stmt(then_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Test {
                cond,
                then_branch,
                or_branch,
                ..
            } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}if ({c}) {{");
                self.write_stmt(then_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}} else {{");
                self.write_stmt(or_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::While { cond, body, .. } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}while ({c}) {{");
                self.write_stmt(body, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Until { cond, body, .. } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}while (!({c})) {{");
                self.write_stmt(body, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::For {
                var,
                start,
                end,
                by,
                body,
                ..
            } => {
                let s = self.emit_expr(start);
                let en = self.emit_expr(end);
                let st = by.as_ref().map(|e| self.emit_expr(e)).unwrap_or_else(|| "1".to_string());
                let _ = writeln!(
                    out,
                    "{pad}for (bcpl_word_t {var} = {s}, __by = {st}, __end = {en}; (__by >= 0 ? {var} <= __end : {var} >= __end); {var} += __by) {{"
                );
                self.write_stmt(body, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Switchon {
                expr,
                cases,
                default,
                ..
            } => {
                let e = self.emit_expr(expr);
                let _ = writeln!(out, "{pad}switch ({e}) {{");
                for c in cases {
                    let _ = writeln!(out, "{pad}case {}LL: {{", c.value);
                    for s in &c.stmts {
                        self.write_stmt(s, out, indent + 2);
                    }
                    let _ = writeln!(out, "{pad}    break;\n{pad}}}");
                }
                if let Some(def) = default {
                    let _ = writeln!(out, "{pad}default: {{");
                    for s in def {
                        self.write_stmt(s, out, indent + 2);
                    }
                    let _ = writeln!(out, "{pad}    break;\n{pad}}}");
                }
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Resultis { value, .. } => {
                let v = self.emit_expr(value);
                let _ = writeln!(out, "{pad}return {v};");
            }
            Stmt::Break { .. } => {
                let _ = writeln!(out, "{pad}break;");
            }
            Stmt::Return { .. } => {
                let _ = writeln!(out, "{pad}return;");
            }
            Stmt::Finish { .. } => {
                let _ = writeln!(out, "{pad}exit(0);");
            }
            Stmt::Call { callee, args, .. } => {
                let a = args.iter().map(|x| self.emit_expr(x)).collect::<Vec<_>>().join(", ");
                let _ = writeln!(out, "{pad}{callee}({a});");
            }
            Stmt::Writen { value, .. } => {
                let v = self.emit_expr(value);
                let _ = writeln!(out, "{pad}bcpl_writen({v});");
            }
            Stmt::Writes { value, .. } => {
                let v = self.emit_expr(value);
                let _ = writeln!(out, "{pad}bcpl_writes({v});");
            }
            Stmt::Writef { fmt, args, .. } => {
                if let Expr::Str(s, _) = fmt {
                    let c_fmt = escape_c_str(
                        &s.replace("%N", "%lld")
                            .replace("%n", "%lld")
                            .replace("%I", "%lld")
                            .replace("%i", "%lld")
                            .replace("%S", "%s")
                            .replace("%s", "%s")
                            .replace("%C", "%c")
                            .replace("%c", "%c"),
                    );
                    if args.is_empty() {
                        let _ = writeln!(out, "{pad}printf(\"{c_fmt}\");");
                    } else {
                        let a = args
                            .iter()
                            .map(|x| format!("(long long)({})", self.emit_expr(x)))
                            .collect::<Vec<_>>()
                            .join(", ");
                        let _ = writeln!(out, "{pad}printf(\"{c_fmt}\", {a});");
                    }
                }
            }
            Stmt::Newline { .. } => {
                let _ = writeln!(out, "{pad}bcpl_newline();");
            }
        }
    }

    fn emit_expr(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::Int(v, _) => format!("{v}LL"),
            Expr::Bool(b, _) => if *b { "-1LL" } else { "0LL" }.to_string(),
            Expr::Str(s, _) => format!("((bcpl_word_t)(intptr_t)\"{}\")", escape_c_str(s)),
            Expr::Ident(n, _) => n.clone(),
            Expr::VecAlloc { size, .. } => {
                let s = self.emit_expr(size);
                format!("bcpl_vec({s})")
            }
            Expr::Unary { op, expr, .. } => {
                let i = self.emit_expr(expr);
                match op {
                    UnOp::Neg => format!("(-({i}))"),
                    UnOp::Not => format!("(({i}) == 0 ? -1LL : 0LL)"),
                    UnOp::Deref => format!("(*((bcpl_word_t *)(intptr_t)({i})))"),
                    UnOp::AddrOf => format!("((bcpl_word_t)(intptr_t)&({i}))"),
                }
            }
            Expr::Binary {
                op, left, right, ..
            } => {
                let l = self.emit_expr(left);
                let r = self.emit_expr(right);
                match op {
                    BinOp::Index => format!("(((bcpl_word_t *)(intptr_t)({l}))[{r}])"),
                    BinOp::Add => format!("({l} + {r})"),
                    BinOp::Sub => format!("({l} - {r})"),
                    BinOp::Mul => format!("({l} * {r})"),
                    BinOp::Div => format!("({l} / {r})"),
                    BinOp::Rem => format!("({l} % {r})"),
                    BinOp::Shl => format!("({l} << {r})"),
                    BinOp::Shr => format!("({l} >> {r})"),
                    BinOp::BitAnd => format!("({l} & {r})"),
                    BinOp::BitOr => format!("({l} | {r})"),
                    BinOp::Eq => format!("(({l} == {r}) ? -1LL : 0LL)"),
                    BinOp::Ne => format!("(({l} != {r}) ? -1LL : 0LL)"),
                    BinOp::Lt => format!("(({l} < {r}) ? -1LL : 0LL)"),
                    BinOp::Le => format!("(({l} <= {r}) ? -1LL : 0LL)"),
                    BinOp::Gt => format!("(({l} > {r}) ? -1LL : 0LL)"),
                    BinOp::Ge => format!("(({l} >= {r}) ? -1LL : 0LL)"),
                }
            }
            Expr::Cond {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                let c = self.emit_expr(cond);
                let t = self.emit_expr(then_expr);
                let e = self.emit_expr(else_expr);
                format!("(({c}) ? ({t}) : ({e}))")
            }
            Expr::Call { callee, args, .. } => {
                let a = args.iter().map(|x| self.emit_expr(x)).collect::<Vec<_>>().join(", ");
                format!("{callee}({a})")
            }
            Expr::Valof { stmts, .. } => {
                self.valof_counter += 1;
                let fname = format!("__bcpl_valof_{}", self.valof_counter);
                let mut body = String::new();
                for s in stmts {
                    self.write_stmt(s, &mut body, 1);
                }
                let _ = writeln!(
                    self.helpers,
                    "static bcpl_word_t {fname}(void) {{\n{body}    return 0;\n}}\n"
                );
                format!("{fname}()")
            }
        }
    }
}

fn escape_c_str(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

pub fn emit_c(program: &Program) -> String {
    CBackend::new().emit(program)
}
