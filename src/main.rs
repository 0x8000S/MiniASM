use std::collections::HashMap;
use std::env::var;
use std::io::{stdout, Write};
use std::process::exit;

#[derive(Debug, Copy, Clone)]
enum MOVOperand {
    Reg(u8),
    Int(i64)
}
#[derive(Debug)]
enum Inst {
    MOV(u8, MOVOperand),
    ADD(u8, u8, u8),
    SUB(u8, u8, u8),
    DIV(u8, u8, u8),
    MUL(u8, u8, u8),
    MOD(u8, u8, u8),
    CMP(u8, u8),
    JMP(usize),
    JE(usize),
    JNE(usize),
    JG(usize),
    JL(usize),
    JGE(usize),
    JLE(usize),
    PUSH(u8),
    POP(u8),
    CALL(usize),
    RET,
    PRINT(u8),
    PRINTC(u8),
    HALT,
    LOAD(u8, u8),
    STORE(u8, u8),
    AND(u8, u8, u8),
    OR(u8, u8, u8),
    XOR(u8, u8, u8),
    NOT(u8, u8),
    SHL(u8, u8, u8),
    SHR(u8, u8, u8),
    INC(u8),
    DEC(u8),
    NEG(u8, u8)
}
fn parse_adders(s: String) -> u8 {
    let mut s = s;
    if s.ends_with(",") {
        s = s.get(0..s.len()-1).unwrap().to_string();
    }
    if s.starts_with("[") && s.ends_with("]") {
        let ret:u8 = parse_to_reg(s.get(1..s.len()-1).unwrap().to_string());
        return ret
    }
    eprintln!("未知的地址格式!");
    exit(-6);
}
fn preprocessing(s: String) -> Vec<String> {
    let mut lines = vec![];
    for i in s.lines() {
        let mut line = i.to_string();
        if line.contains(";") {
            line = line.get(0..line.find(";").unwrap()).unwrap().to_string();
        }
        line = line.trim().to_string();
        if !line.is_empty() {
        lines.push(line);
        }
    }
    lines
}
fn parse_to_reg(r: String) -> u8 {
    if r.to_lowercase().starts_with("r") {
        if r.ends_with(",") {
            let n = r.get(1..r.len()-1).unwrap();
            return n.parse::<u8>().unwrap()
        }
        let n = r.get(1..).unwrap();
        return n.parse::<u8>().unwrap()
    }
    exit(-2)
}
fn parse_to_mov_operand(s: String) -> MOVOperand {
    if let Ok(val) = s.parse::<i64>() {
        MOVOperand::Int(val)
    } else {
        MOVOperand::Reg(parse_to_reg(s))
    }
}
fn parse(s: Vec<String>) -> (Vec<Inst>, usize) {
    let mut label_map = HashMap::new();
    let mut inst_idx = 0usize;
    for v in s.iter() {
        if v.ends_with(":") && !v.contains(" ") {
            label_map.insert(v.get(0..v.find(":").unwrap()).unwrap(), inst_idx);
        } else {
            inst_idx += 1
        }
    }
    let mut inst = vec![];
    for (i, v) in s.iter().enumerate() {
        let vs: Vec<_> = v.split_whitespace().collect();
        let ins = match vs[0].to_uppercase().as_str() {
            "MOV" => {
                if vs.len() != 3 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_to_reg(vs[1].to_string());
                let r2 = parse_to_mov_operand(vs[2].to_string());
                Inst::MOV(r1, r2)
            }
            "ADD" | "SUB" | "DIV" | "MUL" | "MOD" | "AND" | "OR" | "XOR" |
            "SHL" | "SHR" => {
                if vs.len() != 4 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_to_reg(vs[1].to_string());
                let r2 = parse_to_reg(vs[2].to_string());
                let r3 = parse_to_reg(vs[3].to_string());
                match vs[0].to_uppercase().as_str() {
                    "ADD" => Inst::ADD(r1, r2, r3),
                    "SUB" => Inst::SUB(r1, r2, r3),
                    "DIV" => Inst::DIV(r1, r2, r3),
                    "MUL" => Inst::MUL(r1, r2, r3),
                    "MOD" => Inst::MOD(r1, r2, r3),
                    "AND" => Inst::AND(r1, r2, r3),
                    "OR" => Inst::OR(r1, r2, r3),
                    "XOR" => Inst::XOR(r1, r2, r3),
                    "SHL" => Inst::SHL(r1, r2, r3),
                    "SHR" => Inst::SHR(r1, r2, r3),
                    _ => Inst::ADD(r1, r2, r3)
                }
            }
            "CMP" | "NEG" => {
                if vs.len() != 3 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_to_reg(vs[1].to_string());
                let r2 = parse_to_reg(vs[2].to_string());
                match vs[0].to_uppercase().as_str() {
                    "CMP" => Inst::CMP(r1, r2),
                    "NEG" => Inst::NEG(r1, r2),
                    _ => Inst::CMP(r1, r2)
                }
            }
            "JMP" | "JE" | "JNE" | "JG" | "JL" | "JGE" | "JLE" | "CALL" => {
                if vs.len() != 2 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let mut address = 0usize;
                if let Some(val) = label_map.get(vs[1]) {
                    address = *val
                } else {
                    eprintln!("未找到标签: {}", vs[1]);
                    exit(-2);
                }
                match vs[0].to_uppercase().as_str() {
                    "JMP" => Inst::JMP(address),
                    "JE" => Inst::JE(address),
                    "JNE" => Inst::JNE(address),
                    "JG" => Inst::JG(address),
                    "JL" => Inst::JL(address),
                    "JGE" => Inst::JGE(address),
                    "JLE" => Inst::JLE(address),
                    "CALL" => Inst::CALL(address),
                    _ => Inst::JMP(address)
                }
            }
            "RET" | "HALT" => {
                if vs.len() != 1 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                match vs[0].to_uppercase().as_str() {
                    "RET" => Inst::RET,
                    "HALT" => Inst::HALT,
                    _ => Inst::RET
                }
            }
            "PRINT" | "PRINTC" => {
                if vs.len() != 2 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_to_reg(vs[1].to_string());
                match vs[0].to_uppercase().as_str() {
                    "PRINT" => Inst::PRINT(r1),
                    "PRINTC" => Inst::PRINTC(r1),
                    _ => Inst::PRINT(r1)
                }
            }
            "PUSH" | "POP" | "INC" | "DEC" => {
                if vs.len() != 2 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_to_reg(vs[1].to_string());
                match vs[0].to_uppercase().as_str() {
                    "PUSH" => Inst::PUSH(r1),
                    "POP" => Inst::POP(r1),
                    "INC" => Inst::INC(r1),
                    "DEC" => Inst::DEC(r1),
                    _ => Inst::PUSH(r1)
                }
            }
            "LOAD" => {
                if vs.len() != 3 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_to_reg(vs[1].to_string());
                let r2 = parse_adders(vs[2].to_string());
                Inst::LOAD(r1, r2)
            }
            "STORE" => {
                if vs.len() != 3 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_adders(vs[1].to_string());
                let r2 = parse_to_reg(vs[2].to_string());
                Inst::STORE(r1, r2)
            }
            "NOT" => {
                if vs.len() != 3 {
                    eprintln!("{} 非法格式!", vs[0]);
                    exit(-1);
                }
                let r1 = parse_to_reg(vs[1].to_string());
                let r2 = parse_to_reg(vs[2].to_string());
                Inst::NOT(r1, r2)
            }
            _ if v.ends_with(":") && !v.contains(" ") => {
                continue
            }
            _ => {
                eprintln!("未定义的命令!");
                exit(-4);
            }
        };
        inst.push(ins);
    }
    if let Some(val) = label_map.get("_start") {
        (inst, *val)
    } else {
        (inst, 0)
    }
}
struct Flag{z: bool, s: bool}
struct VM {
    pc: usize,
    reg: [i64; 11],
    men: [i64; 1024],
    flags: Flag,
    running: bool,
    program: Vec<Inst>
}
impl VM {
    fn new(program: Vec<Inst>, entry_pc: usize) -> VM {
        VM {
            pc: entry_pc,
            reg: [0;11],
            men: [0;1024],
            flags: Flag {
                z: false,
                s: false
            },
            running: true,
            program
        }
    }
    fn get_reg(&self, r: u8) -> Option<&i64> {
        self.reg.get(r as usize)
    }
    fn set_reg(&mut self, i: u8, r: i64) {
        if i >= 11 {
            exit(-5);
        }
        if i != 0 {
            self.reg[i as usize] = r
        }
    }
    fn aux(&mut self, opt: u8, le: u8, ri: u8, idx: u8) {
        if let Some(val) = self.get_reg(le) {
            if let Some(rval) = self.get_reg(ri) {
                let ret = match opt {
                    0 => val + rval,
                    1 => val - rval,
                    2 => val * rval,
                    3 => {
                        if *rval == 0 {
                            self.running = false;
                            return;
                        }
                        val / rval
                    }
                    4 => val % rval,
                    5 => val & rval,
                    6 => val | rval,
                    7 => val ^ rval,
                    8 => !val,
                    9 => val << (*rval as u32 & 63),
                    10 => val >> (*rval as u32 & 63),
                    _ => 0
                };
                self.set_reg(idx, ret);
                self.flags.z = ret == 0;
                self.flags.s = ret < 0;
            }
        }
    }
    fn run(&mut self) {
        while self.running {
            match self.program[self.pc] {
                Inst::MOV(r, s) => {
                    match s {
                        MOVOperand::Reg(rx) => {
                            if let Some(val) = self.get_reg(rx) {
                                self.set_reg(r, *val)
                            }
                        }
                        MOVOperand::Int(v) => {
                            self.set_reg(r, v)
                        }
                    }
                }
                Inst::ADD(s, l, r) => {
                    self.aux(0, l, r, s);
                }
                Inst::SUB(s, l, r) => {
                    self.aux(1, l, r, s);
                }
                Inst::MUL(s, l, r) => {
                    self.aux(2, l, r, s);
                }
                Inst::DIV(s, l, r) => {
                    self.aux(3, l, r, s);
                }
                Inst::MOD(s, l, r) => {
                    self.aux(4, l, r, s);
                }
                Inst::CMP(l, r) => {
                    if let Some(val) = self.get_reg(l) {
                        if let Some(ravl) = self.get_reg(r) {
                            let ret = val - ravl;
                            self.flags.z = ret == 0;
                            self.flags.s = ret < 0;
                        }
                    }
                }
                Inst::JMP(i) => {
                    self.pc = i;
                    continue;
                }
                Inst::JE(i) => {
                    if self.flags.z {
                        self.pc = i;
                        continue;
                    }
                }
                Inst::JNE(i) => {
                    if !self.flags.z {
                        self.pc = i;
                        continue;
                    }
                }
                Inst::JG(i) => {
                    if !self.flags.z && !self.flags.s {
                        self.pc = i;
                        continue;
                    }
                }
                Inst::JL(i) => {
                    if self.flags.s {
                        self.pc = i;
                        continue;
                    }
                }
                Inst::JGE(i) => {
                    if !self.flags.s {
                        self.pc = i;
                        continue;
                    }
                }
                Inst::JLE(i) => {
                    if self.flags.z || self.flags.s {
                        self.pc = i;
                        continue;
                    }
                }
                Inst::PUSH(v) => {
                    if self.reg[10] >= 1024 {
                        eprintln!("Stack overflow");
                        self.running = false;
                    }
                    if let Some(val) = self.get_reg(v) {
                        self.men[self.reg[10] as usize] = *val;
                        self.reg[10] += 1;
                    }
                }
                Inst::POP(v) => {
                    if self.reg[10] == 0 {
                        eprintln!("Stack underflow");
                        self.running = false;
                    }
                    self.reg[10] -= 1;
                    self.set_reg(v, self.men[self.reg[10] as usize]);
                }
                Inst::CALL(i) => {
                    self.men[self.reg[10] as usize] = (self.pc + 1) as i64;
                    self.reg[10] += 1;
                    self.pc = i;
                    continue;
                }
                Inst::RET => {
                    if self.reg[10] == 0 {
                        eprintln!("Stack underflow");
                        self.running = false;
                    }
                    self.reg[10] -= 1;
                    self.pc = self.men[self.reg[10] as usize] as usize;
                    continue;
                }
                Inst::PRINT(r) => {
                    println!("{}", self.reg[r as usize]);
                }
                Inst::PRINTC(r) => {
                    if let Some(val) = self.get_reg(r) {
                        if *val >= 0 && *val <= 127 {
                            print!("{}", String::from_utf8_lossy(&[*val as u8]));
                            stdout().flush().unwrap();
                        }
                    }
                }
                Inst::LOAD(r, a) => {
                    let a = *self.get_reg(a).unwrap();
                    if a < 0 || a >= 1024 {
                        eprintln!("Segmentation fault");
                        exit(-7);
                    }
                    self.set_reg(r, self.men[a as usize])
                }
                Inst::STORE(a, r) => {
                    let a = *self.get_reg(a).unwrap();
                    if a < 0 || a >= 1024 {
                        eprintln!("Segmentation fault");
                        exit(-7);
                    }
                    self.men[a as usize] = *self.get_reg(r).unwrap();
                }
                Inst::AND(s, l, r) => {
                    self.aux(5, l, r, s);
                }
                Inst::OR(s, l, r) => {
                    self.aux(6, l, r, s);
                }
                Inst::XOR(s, l, r) => {
                    self.aux(7, l, r, s);
                }
                Inst::NOT(s, l) => {
                    self.aux(8, l, 0, s);
                }
                Inst::SHL(s, l, r) => {
                    self.aux(9, l, r, s)
                }
                Inst::SHR(s, l, r) => {
                    self.aux(10, l, r, s)
                }
                Inst::INC(r) => {
                    let val = self.reg[r as usize] + 1;
                    self.reg[r as usize] = val;
                    self.flags.z = val == 0;
                    self.flags.s = val < 0;
                }
                Inst::DEC(r) => {
                    let val = self.reg[r as usize] - 1;
                    self.reg[r as usize] = val;
                    self.flags.z = val == 0;
                    self.flags.s = val < 0;
                }
                Inst::NEG(s, r) => {
                    self.aux(1, 0, r, s);
                }
                Inst::HALT => self.running = false

            }
            self.pc += 1;
        }
    }
}

fn main() {
    let code = "\
_start:
    ; 测试 LOAD/STORE
    MOV R1, 100
    MOV R2, 42
    STORE [R1], R2
    LOAD R3, [R1]
    PRINT R3            ; 应输出 42

    ; 测试 INC/DEC
    MOV R4, 5
    INC R4
    PRINT R4            ; 应输出 6
    DEC R4
    PRINT R4            ; 应输出 5

    ; 测试 AND/OR/XOR/NOT
    MOV R5, 5           ; 二进制 101
    MOV R6, 3           ; 二进制 011
    AND R7, R5, R6
    PRINT R7            ; 应输出 1  (001)
    OR R7, R5, R6
    PRINT R7            ; 应输出 7  (111)
    XOR R7, R5, R6
    PRINT R7            ; 应输出 6  (110)
    NOT R7, R5
    PRINT R7            ; 应输出 -6 (101 取反)

    ; 测试 SHL/SHR
    MOV R8, 1
    MOV R9, 3
    SHL R10, R8, R9
    PRINT R10           ; 应输出 8  (1 << 3)
    SHR R10, R10, R9
    PRINT R10           ; 应输出 1  (8 >> 3)

    ; 测试 NEG
    MOV R1, 5
    NEG R2, R1
    PRINT R2            ; 应输出 -5

    HALT
";
    let ins = parse(preprocessing(code.to_string()));
    let mut vm = VM::new(ins.0, ins.1);
    vm.run();
}
