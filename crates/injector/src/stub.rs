//! Builds the x64 routine that runs on one thread in the target.
//!
//! The routine receives a pointer to a data block (kept in rbx). The block holds the
//! resolved function addresses, the inputs, and the results the injector reads back.

/// Every slot is 8 bytes. Order defines the offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Slot {
    FnGetRootDomain, FnThreadAttach, FnThreadDetach, FnImageOpen, FnAssemblyLoad,
    FnAssemblyGetImage, FnClassFromName, FnGetMethod, FnInvoke, FnObjectToString, FnStringToUtf8,
    DllPtr, NamePtr, NamespacePtr, ClassPtr, MethodPtr,
    Step, Domain, Thread, Image, Status, Assembly, AsmImage, Class, Method,
    Exception, Exception2, ExceptionString, ExceptionUtf8,
    Count,
}

impl Slot {
    pub const fn offset(self) -> usize {
        self as usize * 8
    }
}
pub const BLOCK_SIZE: usize = Slot::Count as usize * 8;

pub const EXPORTS: [(&str, Slot); 11] = [
    ("mono_get_root_domain", Slot::FnGetRootDomain),
    ("mono_thread_attach", Slot::FnThreadAttach),
    ("mono_thread_detach", Slot::FnThreadDetach),
    ("mono_image_open_from_data_with_name", Slot::FnImageOpen),
    ("mono_assembly_load_from_full", Slot::FnAssemblyLoad),
    ("mono_assembly_get_image", Slot::FnAssemblyGetImage),
    ("mono_class_from_name", Slot::FnClassFromName),
    ("mono_class_get_method_from_name", Slot::FnGetMethod),
    ("mono_runtime_invoke", Slot::FnInvoke),
    ("mono_object_to_string", Slot::FnObjectToString),
    ("mono_string_to_utf8", Slot::FnStringToUtf8),
];

pub const STEPS: [&str; 10] = [
    "start thread", "get root domain", "attach thread", "open image", "load assembly",
    "get assembly image", "find class", "find method", "run entry point", "finished",
];
pub const DONE: u64 = 9;

#[derive(Clone, Copy)]
enum Arg {
    /// The value stored in a slot.
    Val(Slot),
    /// The address of a slot.
    Addr(Slot),
    Imm(u32),
}
use Arg::*;

#[derive(Default)]
struct Asm {
    code: Vec<u8>,
    to_end: Vec<usize>,
}

impl Asm {
    fn raw(&mut self, b: &[u8]) {
        self.code.extend_from_slice(b);
    }
    fn disp(&mut self, op: &[u8], s: Slot) {
        self.raw(op);
        self.raw(&(s.offset() as u32).to_le_bytes());
    }
    /// Windows x64 call: four register arguments, then [rsp+20h], [rsp+28h].
    fn call(&mut self, f: Slot, args: &[Arg]) {
        const REG: [(u8, u8, &[u8]); 4] =
            [(0x48, 0x8B, &[0xB9]), (0x48, 0x93, &[0xBA]), (0x4C, 0x83, &[0x41, 0xB8]), (0x4C, 0x8B, &[0x41, 0xB9])];
        for (i, a) in args.iter().enumerate().skip(4) {
            let at = 0x20 + (i as u8 - 4) * 8;
            match *a {
                Val(s) => self.disp(&[0x48, 0x8B, 0x83], s),
                Addr(s) => self.disp(&[0x48, 0x8D, 0x83], s),
                Imm(v) => {
                    self.raw(&[0xB8]);
                    self.raw(&v.to_le_bytes());
                }
            }
            self.raw(&[0x48, 0x89, 0x44, 0x24, at]);
        }
        for (a, (rex, modrm, imm)) in args.iter().zip(REG) {
            match *a {
                Val(s) => self.disp(&[rex, 0x8B, modrm], s),
                Addr(s) => self.disp(&[rex, 0x8D, modrm], s),
                Imm(v) => {
                    self.raw(imm);
                    self.raw(&v.to_le_bytes());
                }
            }
        }
        self.disp(&[0xFF, 0x93], f);
    }
    fn step(&mut self, n: u32) {
        self.disp(&[0xC7, 0x83], Slot::Step);
        self.raw(&n.to_le_bytes());
    }
    fn store(&mut self, s: Slot) {
        self.disp(&[0x48, 0x89, 0x83], s);
    }
    fn end_if_null(&mut self) {
        self.raw(&[0x48, 0x85, 0xC0, 0x0F, 0x84]);
        self.to_end.push(self.code.len());
        self.raw(&[0; 4]);
    }
}

pub fn build() -> Vec<u8> {
    use Slot::*;
    let mut a = Asm::default();
    a.raw(&[0x53]); // push rbx (stack is now 16-byte aligned)
    a.raw(&[0x48, 0x83, 0xEC, 0x30]); // sub rsp, 30h
    a.raw(&[0x48, 0x89, 0xCB]); // mov rbx, rcx

    let calls: [(Slot, &[Arg], Slot); 7] = [
        (FnGetRootDomain, &[], Domain),
        (FnThreadAttach, &[Val(Domain)], Thread),
        // (data, len, need_copy = 1, status, refonly = 0, name); len is patched by the caller
        (FnImageOpen, &[Val(DllPtr), Imm(LEN_MARKER), Imm(1), Addr(Status), Imm(0), Val(NamePtr)], Image),
        (FnAssemblyLoad, &[Val(Image), Val(NamePtr), Addr(Status), Imm(0)], Assembly),
        (FnAssemblyGetImage, &[Val(Assembly)], AsmImage),
        (FnClassFromName, &[Val(AsmImage), Val(NamespacePtr), Val(ClassPtr)], Class),
        (FnGetMethod, &[Val(Class), Val(MethodPtr), Imm(0)], Method),
    ];
    for (i, (f, args, result)) in calls.into_iter().enumerate() {
        a.step(i as u32 + 1);
        a.call(f, args);
        a.store(result);
        a.end_if_null();
    }
    a.step(8);
    a.call(FnInvoke, &[Val(Method), Imm(0), Imm(0), Addr(Exception)]);
    a.disp(&[0x48, 0x8B, 0x83], Exception);
    a.raw(&[0x48, 0x85, 0xC0, 0x0F, 0x85]); // jnz -> describe exception
    let to_exception = a.code.len();
    a.raw(&[0; 4]);
    a.step(DONE as u32);
    a.raw(&[0xE9]);
    a.to_end.push(a.code.len());
    a.raw(&[0; 4]);

    let here = a.code.len();
    patch(&mut a.code, to_exception, here);
    a.call(FnObjectToString, &[Val(Exception), Addr(Exception2)]);
    a.store(ExceptionString);
    a.end_if_null();
    a.call(FnStringToUtf8, &[Val(ExceptionString)]);
    a.store(ExceptionUtf8);

    let end = a.code.len();
    for at in std::mem::take(&mut a.to_end) {
        patch(&mut a.code, at, end);
    }
    a.disp(&[0x48, 0x8B, 0x8B], Thread); // mov rcx, [thread]
    a.raw(&[0x48, 0x85, 0xC9, 0x74, 0x06]); // skip the 6-byte call if never attached
    a.disp(&[0xFF, 0x93], FnThreadDetach);
    a.raw(&[0x31, 0xC0, 0x48, 0x83, 0xC4, 0x30, 0x5B, 0xC3]); // return 0
    a.code
}

const LEN_MARKER: u32 = 0x5EED_1E57;

pub fn build_with_len(len: u32) -> Vec<u8> {
    let mut code = build();
    let at = code
        .windows(4)
        .position(|w| w == LEN_MARKER.to_le_bytes())
        .expect("length marker is always emitted");
    code[at..at + 4].copy_from_slice(&len.to_le_bytes());
    code
}

fn patch(code: &mut [u8], at: usize, target: usize) {
    let rel = (target as i64 - (at as i64 + 4)) as i32;
    code[at..at + 4].copy_from_slice(&rel.to_le_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prologue_and_epilogue() {
        let c = build();
        assert_eq!(c[..8], [0x53, 0x48, 0x83, 0xEC, 0x30, 0x48, 0x89, 0xCB]);
        assert_eq!(c[c.len() - 2..], [0x5B, 0xC3]);
    }

    #[test]
    fn length_is_patched_once() {
        let c = build_with_len(0x1234);
        assert!(!c.windows(4).any(|w| w == LEN_MARKER.to_le_bytes()));
        assert_eq!(c.len(), build().len());
    }
}
