use crate::bytecode::{BytecodeModule, Op};
use crate::error::BcplError;
use std::collections::HashMap;

struct CallFrame {
    return_ip: usize,
    scope_depth: usize,
    valof_depth: usize,
}

struct ValofFrame {
    scope_depth: usize,
    exit_ip: usize,
}

/// Word-addressed BCPL virtual machine (`i64` words + string table).
pub struct Vm {
    stack: Vec<i64>,
    mem: Vec<i64>,
    strings: Vec<String>,
    scopes: Vec<HashMap<String, usize>>, // var -> address in `mem`
    call_frames: Vec<CallFrame>,
    valof_frames: Vec<ValofFrame>,
    output: String,
    max_steps: usize,
}

impl Vm {
    pub fn new() -> Self {
        Self {
            stack: Vec::new(),
            mem: vec![0], // word 0 reserved as null
            strings: Vec::new(),
            scopes: vec![HashMap::new()],
            call_frames: Vec::new(),
            valof_frames: Vec::new(),
            output: String::new(),
            max_steps: 2_000_000,
        }
    }

    fn alloc_word(&mut self, val: i64) -> usize {
        let addr = self.mem.len();
        self.mem.push(val);
        addr
    }

    fn alloc_str(&mut self, s: String) -> i64 {
        let idx = self.strings.len() as i64;
        self.strings.push(s);
        // Tag string handles cleanly in high range or lookup table; BCPL strings are word handles
        -(idx + 1_000_000)
    }

    fn get_str(&self, handle: i64) -> Option<&str> {
        if handle <= -1_000_000 {
            let idx = (-handle - 1_000_000) as usize;
            self.strings.get(idx).map(String::as_str)
        } else {
            None
        }
    }

    pub fn execute(&mut self, module: &BytecodeModule) -> Result<String, BcplError> {
        let mut ip = 0usize;
        let mut steps = 0usize;

        while ip < module.code.len() {
            steps += 1;
            if steps > self.max_steps {
                return Err(BcplError::Runtime {
                    msg: "execution step limit exceeded".to_string(),
                });
            }

            match &module.code[ip] {
                Op::PushWord(w) => self.stack.push(*w),
                Op::PushStr(s) => {
                    let h = self.alloc_str(s.clone());
                    self.stack.push(h);
                }
                Op::Load(name) => {
                    let addr = self.lookup_addr(name)?;
                    self.stack.push(self.mem[addr]);
                }
                Op::Define(name) => {
                    let val = self.pop()?;
                    let addr = self.alloc_word(val);
                    if let Some(top) = self.scopes.last_mut() {
                        top.insert(name.clone(), addr);
                    }
                }
                Op::Store(name) => {
                    let val = self.pop()?;
                    let addr = self.lookup_addr(name)?;
                    self.mem[addr] = val;
                }
                Op::AddrOf(name) => {
                    let addr = self.lookup_addr(name)?;
                    self.stack.push(addr as i64);
                }
                Op::VecAlloc => {
                    let size = self.pop()?;
                    if size < 0 {
                        return Err(BcplError::Runtime {
                            msg: format!("negative VEC size {size}"),
                        });
                    }
                    let base = self.mem.len();
                    self.mem.resize(base + (size as usize) + 1, 0);
                    self.stack.push(base as i64);
                }
                Op::LoadMem => {
                    let addr = self.pop()?;
                    let v = self.mem.get(addr as usize).copied().ok_or_else(|| BcplError::Runtime {
                        msg: format!("invalid memory read at word {addr}"),
                    })?;
                    self.stack.push(v);
                }
                Op::StoreMem => {
                    let val = self.pop()?;
                    let addr = self.pop()?;
                    let slot = self.mem.get_mut(addr as usize).ok_or_else(|| BcplError::Runtime {
                        msg: format!("invalid memory write at word {addr}"),
                    })?;
                    *slot = val;
                }
                Op::EnterScope => self.scopes.push(HashMap::new()),
                Op::ExitScope => {
                    if self.scopes.len() > 1 {
                        self.scopes.pop();
                    }
                }
                Op::Neg => {
                    let a = self.pop()?;
                    self.stack.push(-a);
                }
                Op::Not => {
                    let a = self.pop()?;
                    self.stack.push(if a == 0 { -1 } else { 0 });
                }
                Op::Add => self.bin(|a, b| a.wrapping_add(b))?,
                Op::Sub => self.bin(|a, b| a.wrapping_sub(b))?,
                Op::Mul => self.bin(|a, b| a.wrapping_mul(b))?,
                Op::Div => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    if b == 0 {
                        return Err(BcplError::Runtime {
                            msg: "division by zero".to_string(),
                        });
                    }
                    self.stack.push(a / b);
                }
                Op::Rem => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    if b == 0 {
                        return Err(BcplError::Runtime {
                            msg: "REM by zero".to_string(),
                        });
                    }
                    self.stack.push(a % b);
                }
                Op::Shl => self.bin(|a, b| a.wrapping_shl(b as u32))?,
                Op::Shr => self.bin(|a, b| a.wrapping_shr(b as u32))?,
                Op::BitAnd => self.bin(|a, b| a & b)?,
                Op::BitOr => self.bin(|a, b| a | b)?,
                Op::Eq => self.cmp(|a, b| a == b)?,
                Op::Ne => self.cmp(|a, b| a != b)?,
                Op::Lt => self.cmp(|a, b| a < b)?,
                Op::Le => self.cmp(|a, b| a <= b)?,
                Op::Gt => self.cmp(|a, b| a > b)?,
                Op::Ge => self.cmp(|a, b| a >= b)?,
                Op::Jump(t) => {
                    ip = *t;
                    continue;
                }
                Op::JumpIfFalse(t) => {
                    let c = self.pop()?;
                    if c == 0 {
                        ip = *t;
                        continue;
                    }
                }
                Op::Call { name, argc } => {
                    let meta = module.functions.get(name).ok_or_else(|| BcplError::Runtime {
                        msg: format!("undefined function '{name}'"),
                    })?;
                    let mut args = Vec::with_capacity(*argc);
                    for _ in 0..*argc {
                        args.push(self.pop()?);
                    }
                    args.reverse();
                    self.call_frames.push(CallFrame {
                        return_ip: ip + 1,
                        scope_depth: self.scopes.len(),
                        valof_depth: self.valof_frames.len(),
                    });
                    let mut scope = HashMap::new();
                    for (p, v) in meta.params.iter().zip(args.into_iter()) {
                        let addr = self.alloc_word(v);
                        scope.insert(p.clone(), addr);
                    }
                    self.scopes.push(scope);
                    ip = meta.entry_ip;
                    continue;
                }
                Op::Return => {
                    let frame = self.call_frames.pop().ok_or_else(|| BcplError::Runtime {
                        msg: "RETURN outside function".to_string(),
                    })?;
                    while self.scopes.len() > frame.scope_depth {
                        self.scopes.pop();
                    }
                    while self.valof_frames.len() > frame.valof_depth {
                        self.valof_frames.pop();
                    }
                    ip = frame.return_ip;
                    continue;
                }
                Op::ValofEnter => {
                    let exit_ip = find_matching_valof_exit(&module.code, ip + 1)?;
                    self.valof_frames.push(ValofFrame {
                        scope_depth: self.scopes.len(),
                        exit_ip,
                    });
                    self.scopes.push(HashMap::new());
                }
                Op::ValofReturn => {
                    let vf = self.valof_frames.pop().ok_or_else(|| BcplError::Runtime {
                        msg: "RESULTIS outside VALOF".to_string(),
                    })?;
                    while self.scopes.len() > vf.scope_depth {
                        self.scopes.pop();
                    }
                    ip = vf.exit_ip;
                    continue;
                }
                Op::Writen => {
                    let w = self.pop()?;
                    self.output.push_str(&format!("{w}"));
                }
                Op::Writes => {
                    let w = self.pop()?;
                    if let Some(s) = self.get_str(w).map(str::to_string) {
                        self.output.push_str(&s);
                    } else {
                        self.output.push_str(&format!("{w}"));
                    }
                }
                Op::Writef(argc) => {
                    let mut args = Vec::with_capacity(*argc);
                    for _ in 0..*argc {
                        args.push(self.pop()?);
                    }
                    args.reverse();
                    let fmt_handle = self.pop()?;
                    let fmt = self.get_str(fmt_handle).unwrap_or("").to_string();
                    let mut arg_i = 0usize;
                    let mut chars = fmt.chars();
                    while let Some(c) = chars.next() {
                        if c == '%' {
                            match chars.next() {
                                Some('N') | Some('n') | Some('I') | Some('i') => {
                                    let v = args.get(arg_i).copied().unwrap_or(0);
                                    arg_i += 1;
                                    self.output.push_str(&format!("{v}"));
                                }
                                Some('S') | Some('s') => {
                                    let v = args.get(arg_i).copied().unwrap_or(0);
                                    arg_i += 1;
                                    if let Some(s) = self.get_str(v).map(str::to_string) {
                                        self.output.push_str(&s);
                                    }
                                }
                                Some('C') | Some('c') => {
                                    let v = args.get(arg_i).copied().unwrap_or(0);
                                    arg_i += 1;
                                    if let Some(ch) = char::from_u32(v as u32) {
                                        self.output.push(ch);
                                    }
                                }
                                Some(other) => {
                                    self.output.push('%');
                                    self.output.push(other);
                                }
                                None => self.output.push('%'),
                            }
                        } else {
                            self.output.push(c);
                        }
                    }
                }
                Op::Newline => self.output.push('\n'),
                Op::Pop => {
                    self.pop()?;
                }
                Op::Halt => break,
            }
            ip += 1;
        }

        Ok(self.output.clone())
    }

    fn pop(&mut self) -> Result<i64, BcplError> {
        self.stack.pop().ok_or_else(|| BcplError::Runtime {
            msg: "VM stack underflow".to_string(),
        })
    }

    fn lookup_addr(&self, name: &str) -> Result<usize, BcplError> {
        for scope in self.scopes.iter().rev() {
            if let Some(&addr) = scope.get(name) {
                return Ok(addr);
            }
        }
        Err(BcplError::Runtime {
            msg: format!("undefined variable '{name}'"),
        })
    }

    fn bin(&mut self, f: fn(i64, i64) -> i64) -> Result<(), BcplError> {
        let b = self.pop()?;
        let a = self.pop()?;
        self.stack.push(f(a, b));
        Ok(())
    }

    fn cmp(&mut self, f: fn(i64, i64) -> bool) -> Result<(), BcplError> {
        let b = self.pop()?;
        let a = self.pop()?;
        self.stack.push(if f(a, b) { -1 } else { 0 });
        Ok(())
    }
}

fn find_matching_valof_exit(code: &[Op], start_ip: usize) -> Result<usize, BcplError> {
    let mut depth = 1usize;
    let mut i = start_ip;
    while i < code.len() {
        match &code[i] {
            Op::ValofEnter => depth += 1,
            Op::ValofReturn => {
                if i > 0 && matches!(code[i - 1], Op::PushWord(0)) {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(i + 1);
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    Err(BcplError::Runtime {
        msg: "malformed VALOF block".to_string(),
    })
}

pub fn execute(module: &BytecodeModule) -> Result<String, BcplError> {
    Vm::new().execute(module)
}
