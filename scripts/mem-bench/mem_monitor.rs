//! silens memory benchmark sampler (std-only, Windows).
//!
//! Launches each editor with an isolated profile and measures the whole
//! process tree (main process + children such as language servers) through
//! Toolhelp32 + GetProcessMemoryInfo + GetProcessTimes. Window detection is
//! done by polling EnumWindows for a visible top-level window owned by the
//! launched process.

#![allow(non_snake_case, dead_code)]

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::fs;
use std::io::Write as IoWrite;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const PROCESS_TERMINATE: u32 = 0x0001;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const PROCESS_VM_READ: u32 = 0x0010;
const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;

#[repr(C)]
struct FILETIME {
    lo: u32,
    hi: u32,
}

#[repr(C)]
struct PROCESS_MEMORY_COUNTERS {
    cb: u32,
    page_fault_count: u32,
    peak_working_set_size: usize,
    working_set_size: usize,
    quota_peak_paged_pool_usage: usize,
    quota_paged_pool_usage: usize,
    quota_peak_non_paged_pool_usage: usize,
    quota_non_paged_pool_usage: usize,
    pagefile_usage: usize,
    peak_pagefile_usage: usize,
    private_usage: usize,
}

#[repr(C)]
struct PROCESSENTRY32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> *mut c_void;
    fn Process32FirstW(hSnapshot: *mut c_void, lppe: *mut PROCESSENTRY32W) -> i32;
    fn Process32NextW(hSnapshot: *mut c_void, lppe: *mut PROCESSENTRY32W) -> i32;
    fn OpenProcess(dwDesiredAccess: u32, bInheritHandle: i32, dwProcessId: u32) -> *mut c_void;
    fn CloseHandle(hObject: *mut c_void) -> i32;
    
    fn GetProcessTimes(
        hProcess: *mut c_void,
        lpCreationTime: *mut FILETIME,
        lpExitTime: *mut FILETIME,
        lpKernelTime: *mut FILETIME,
        lpUserTime: *mut FILETIME,
    ) -> i32;
    fn TerminateProcess(hProcess: *mut c_void, uExitCode: u32) -> i32;
}

#[link(name = "psapi")]
unsafe extern "system" {
    fn GetProcessMemoryInfo(
        hProcess: *mut c_void,
        ppsmemCounters: *mut PROCESS_MEMORY_COUNTERS,
        cb: u32,
    ) -> i32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn EnumWindows(
        lpEnumFunc: extern "system" fn(*mut c_void, isize) -> i32,
        lParam: isize,
    ) -> i32;
    fn GetWindowThreadProcessId(hWnd: *mut c_void, lpdwProcessId: *mut u32) -> u32;
    fn IsWindowVisible(hWnd: *mut c_void) -> i32;
}

struct ProcSnap {
    pid: u32,
    ppid: u32,
    threads: u32,
    name: String,
}

fn snapshot() -> Vec<ProcSnap> {
    let mut out = Vec::new();
    let h = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if h.is_null() || h as isize == -1 {
        return out;
    }
    let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
    entry.dw_size = std::mem::size_of::<PROCESSENTRY32W>() as u32;
    let mut ok = unsafe { Process32FirstW(h, &mut entry) };
    while ok != 0 {
        let len = entry
            .sz_exe_file
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(entry.sz_exe_file.len());
        let name = String::from_utf16_lossy(&entry.sz_exe_file[..len]);
        out.push(ProcSnap {
            pid: entry.th32_process_id,
            ppid: entry.th32_parent_process_id,
            threads: entry.cnt_threads,
            name,
        });
        ok = unsafe { Process32NextW(h, &mut entry) };
    }
    unsafe { CloseHandle(h) };
    out
}

/// All pids in the tree rooted at `root`, root first.
fn descendants(snaps: &[ProcSnap], root: u32) -> Vec<u32> {
    let mut children: HashMap<u32, Vec<u32>> = HashMap::new();
    for p in snaps {
        children.entry(p.ppid).or_default().push(p.pid);
    }
    let mut out = vec![root];
    let mut seen = HashSet::new();
    seen.insert(root);
    let mut i = 0;
    while i < out.len() {
        let cur = out[i];
        if let Some(cs) = children.get(&cur) {
            for &c in cs {
                if c != root && seen.insert(c) {
                    out.push(c);
                }
            }
        }
        i += 1;
    }
    out
}

struct ProcMem {
    ws: f64,
    private: f64,
    peak_ws: f64,
    cpu_ms: f64,
}

unsafe fn query_mem(pid: u32) -> Option<ProcMem> {
    let mut h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, 0, pid) };
    if h.is_null() {
        h = unsafe { OpenProcess(0x0400 | PROCESS_VM_READ, 0, pid) };
    }
    if h.is_null() {
        return None;
    }
    let mut counters: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
    counters.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let ok_mem = unsafe { GetProcessMemoryInfo(h, &mut counters, counters.cb) } != 0;
    let mut c: FILETIME = unsafe { std::mem::zeroed() };
    let mut e: FILETIME = unsafe { std::mem::zeroed() };
    let mut k: FILETIME = unsafe { std::mem::zeroed() };
    let mut u: FILETIME = unsafe { std::mem::zeroed() };
    let ok_times = unsafe { GetProcessTimes(h, &mut c, &mut e, &mut k, &mut u) } != 0;
    unsafe { CloseHandle(h) };
    if !ok_mem {
        return None;
    }
    let kt = ((k.hi as u64) << 32) | k.lo as u64;
    let ut = ((u.hi as u64) << 32) | u.lo as u64;
    Some(ProcMem {
        ws: counters.working_set_size as f64,
        private: counters.private_usage as f64,
        peak_ws: counters.peak_working_set_size as f64,
        cpu_ms: if ok_times { (kt + ut) as f64 / 10_000.0 } else { -1.0 },
    })
}

fn terminate(pid: u32) {
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
        if !h.is_null() {
            TerminateProcess(h, 1);
            CloseHandle(h);
        }
    }
}

struct WindowSearch {
    pid: u32,
    found: bool,
}

extern "system" fn enum_proc(hwnd: *mut c_void, lparam: isize) -> i32 {
    unsafe {
        let search = &mut *(lparam as *mut WindowSearch);
        if IsWindowVisible(hwnd) != 0 {
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == search.pid {
                search.found = true;
                return 0;
            }
        }
    }
    1
}

fn window_visible(pid: u32) -> bool {
    let mut search = WindowSearch { pid, found: false };
    unsafe {
        EnumWindows(enum_proc, &mut search as *mut WindowSearch as isize);
    }
    search.found
}

fn kill_run(pid: u32, child: &mut Child) {
    for _ in 0..4 {
        let snaps = snapshot();
        let pids = descendants(&snaps, pid);
        if pids.len() <= 1 {
            break;
        }
        for &p in pids.iter().rev() {
            if p != pid {
                terminate(p);
            }
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    terminate(pid);
    for _ in 0..200 {
        if let Ok(Some(_)) = child.try_wait() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn copy_dir_all(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let dst = to.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&entry.path(), &dst)?;
        } else {
            fs::copy(entry.path(), &dst)?;
        }
    }
    Ok(())
}

fn write_if_missing(path: &Path, content: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if !path.exists() {
        fs::write(path, content)?;
    }
    Ok(())
}

fn strip_verbatim(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    if let Some(rest) = s.strip_prefix(r"\\?\") {
        PathBuf::from(rest)
    } else {
        p
    }
}

fn file_uri(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file:///");
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/@:".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn find_exe(apps: &Path, app: &str, silens_exe: &Path) -> PathBuf {
    match app {
        "silens" => silens_exe.to_path_buf(),
        "idetea" => apps.join("idetea").join("idetea.exe"),
        "lite" => apps.join("lite").join("lite-anvil.exe"),
        "winc" => apps.join("winc").join("winc.exe"),
        "ochrepad" => apps.join("ochrepad").join("ochrepad.exe"),
        other => PathBuf::from(other),
    }
}

struct Bench {
    root: PathBuf,
    data: PathBuf,
    apps: PathBuf,
    apps_src: PathBuf,
    out: PathBuf,
    log_path: PathBuf,
    fixture_root: PathBuf,
    empty: PathBuf,
    real_appdata: PathBuf,
    silens_exe: PathBuf,
    rust_analyzer: PathBuf,
    silens_renderer: Option<String>,
    silens_facts: bool,
}

impl Bench {
    fn setup(&self) -> Result<(), String> {
        for d in [
            self.root.clone(),
            self.apps.clone(),
            self.root.join("fixtures").join("rustapp").join("src"),
            self.empty.clone(),
            self.root.join("profiles"),
        ] {
            fs::create_dir_all(&d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
        }
        // Portable copies for apps whose state sits beside the exe.
        let lite_dst = self.apps.join("lite");
        if !lite_dst.join("lite-anvil.exe").exists() {
            copy_dir_all(&self.apps_src.join("lite"), &lite_dst)
                .map_err(|e| format!("copy lite: {e}"))?;
        }
        let lite_user = lite_dst.join("user");
        if lite_user.exists() {
            let _ = fs::remove_dir_all(&lite_user);
        }
        let winc_dst = self.apps.join("winc");
        if !winc_dst.join("winc.exe").exists() {
            copy_dir_all(&self.apps_src.join("winc"), &winc_dst)
                .map_err(|e| format!("copy winc: {e}"))?;
        }
        for (name, exe_name) in [("idetea", "idetea.exe"), ("ochrepad", "ochrepad.exe")] {
            let dst = self.apps.join(name);
            if !dst.join(exe_name).exists() {
                copy_dir_all(&self.apps_src.join(name), &dst)
                    .map_err(|e| format!("copy {name}: {e}"))?;
            }
        }
        if let Some(parent) = self.out.parent() {
            fs::create_dir_all(parent).ok();
        }
        // Rust fixture project for the LSP scenario (no dependencies).
        let cargo = self.root.join("fixtures").join("rustapp");
        write_if_missing(
            &cargo.join("Cargo.toml"),
            "[package]\nname = \"rustapp\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
        )
        .map_err(|e| format!("fixture Cargo.toml: {e}"))?;
        write_if_missing(
            &cargo.join("src").join("main.rs"),
            "struct Counter {\n    value: i64,\n}\n\nimpl Counter {\n    fn new(value: i64) -> Self {\n        Self { value }\n    }\n\n    fn add(&mut self, n: i64) -> i64 {\n        self.value += n;\n        self.value\n    }\n}\n\nfn helper(x: i64) -> i64 {\n    x * 2 + 1\n}\n\nfn main() {\n    let mut c = Counter::new(3);\n    let total = c.add(helper(4));\n    println!(\"{total}\");\n}\n",
        )
        .map_err(|e| format!("fixture main.rs: {e}"))?;
        Ok(())
    }
}

struct Scenario {
    name: &'static str,
    file: &'static str,
    lsp: &'static str,
}

const SCENARIOS: &[Scenario] = &[
    Scenario { name: "idle", file: "", lsp: "off" },
    Scenario { name: "open_1mb", file: "sample-1mb.txt", lsp: "off" },
    Scenario { name: "open_10mb", file: "sample-10mb.txt", lsp: "off" },
    Scenario { name: "open_100mb", file: "sample-100mb.txt", lsp: "off" },
    Scenario { name: "code_8mb_rs", file: "code-8mb.rs", lsp: "off" },
    Scenario { name: "json_4mb_json", file: "json-4mb.json", lsp: "off" },
    Scenario { name: "longline_4mb_txt", file: "longline-4mb.txt", lsp: "off" },
    Scenario { name: "markdown_2mb_md", file: "markdown-2mb.md", lsp: "off" },
    Scenario { name: "table_2mb_csv", file: "table-2mb.csv", lsp: "off" },
    Scenario { name: "lsp_rust", file: "", lsp: "off,on" },
];

fn prep_command(
    bench: &Bench,
    editor: &str,
    scenario: &Scenario,
    lsp: &str,
    rep: u32,
    exe: &Path,
) -> Result<(Command, PathBuf), String> {
    let tag = format!("{}-{}-{}-r{}", editor, scenario.name, lsp, rep);
    let pdir = bench.root.join("profiles").join(&tag);
    if pdir.exists() {
        fs::remove_dir_all(&pdir).map_err(|e| format!("clean profile {}: {e}", pdir.display()))?;
    }
    let roam = pdir.join("Roaming");
    let local = pdir.join("Local");
    let lite_user = pdir.join("lite-user");
    for d in [&roam, &local, &lite_user] {
        fs::create_dir_all(d).map_err(|e| format!("mkdir {}: {e}", d.display()))?;
    }

    let mut cmd = Command::new(exe);
    cmd.current_dir(&bench.empty)
        .env("APPDATA", &roam)
        .env("LOCALAPPDATA", &local)
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_STATE_HOME")
        .env_remove("LITE_USERDIR")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let root_str = bench.fixture_root.to_string_lossy().to_string();
    match editor {
        "silens" => {
            // Optional stage-level memory facts next to this run's profile.
            if bench.silens_facts {
                cmd.env("SILENS_MEM_FACTS", pdir.join("mem-facts.log"));
            }
            if lsp == "on" {
                let dir = roam.join("silens");
                fs::create_dir_all(&dir).map_err(|e| format!("silens profile: {e}"))?;
                let text = format!(
                    "enabled = true\napproved = {root_str}\t{lang}\t{cmd}\n",
                    lang = "rust",
                    cmd = "rust-analyzer"
                );
                fs::write(dir.join("lsp.conf"), text).map_err(|e| format!("write lsp.conf: {e}"))?;
            }
        }
        "idetea" => {
            let dir = roam.join("idetea");
            fs::create_dir_all(&dir).map_err(|e| format!("idetea profile: {e}"))?;
            let enabled = if lsp == "on" { "true" } else { "false" };
            fs::write(dir.join("config.toml"), format!("[lsp]\nenabled = {enabled}\n"))
                .map_err(|e| format!("write idetea config: {e}"))?;
            if lsp == "on" {
                // idetea hands the process working directory to rust-analyzer as its project
                // root. Started from the empty scratch folder it would open an empty project
                // and the server would never index the fixture crate.
                cmd.current_dir(&bench.fixture_root);
            }
        }
        "lite" => {
            cmd.env("LITE_USERDIR", &lite_user);
            if lsp == "off" {
                fs::write(
                    lite_user.join("lsp.json"),
                    r#"{"rust_analyzer":{"autostart":false}}"#,
                )
                .map_err(|e| format!("write lite lsp.json: {e}"))?;
            }
        }
        "winc" => {
            let app_dir = bench.apps.join("winc");
            let data = app_dir.join("data");
            if data.exists() {
                fs::remove_dir_all(&data).map_err(|e| format!("clean winc data: {e}"))?;
            }
            fs::create_dir_all(&data).map_err(|e| format!("mkdir winc data: {e}"))?;
            let config = if lsp == "on" {
                r#"{"lsp":{"enabled":true,"autoStart":true}}"#
            } else {
                r#"{"lsp":{"enabled":false}}"#
            };
            fs::write(data.join("config.json"), config).map_err(|e| format!("winc config: {e}"))?;
            if lsp == "on" {
                let root_uri = file_uri(&bench.fixture_root);
                let prog_uri = file_uri(&bench.rust_analyzer);
                let record = format!("[\"{root_uri}\",\"{prog_uri}\"]");
                let state = format!("{{\"lspApproved\":[\"{}\"]}}", json_escape(&record));
                fs::write(data.join("state.json"), state)
                    .map_err(|e| format!("winc state: {e}"))?;
            }
        }
        "ochrepad" => {
            // ochrepad resolves its config directory through the Windows known
            // folder, not %APPDATA%, so the real location is reset per run.
            let real = bench.real_appdata.join("ochrepad");
            if real.exists() {
                fs::remove_dir_all(&real).map_err(|e| format!("clean ochrepad real: {e}"))?;
            }
            for base in [&real, &roam.join("ochrepad")] {
                let cfg = base.join("config");
                fs::create_dir_all(&cfg).map_err(|e| format!("mkdir ochrepad config: {e}"))?;
                let settings = if lsp == "on" {
                    format!(
                        "{{\"language_servers\":true,\"lsp_trusted\":[\"{}\"]}}",
                        json_escape(&root_str)
                    )
                } else {
                    r#"{"language_servers":false}"#.to_string()
                };
                fs::write(cfg.join("settings.json"), settings)
                    .map_err(|e| format!("write ochrepad settings: {e}"))?;
            }
        }
        other => return Err(format!("unknown editor {other}")),
    }

    // The file to open on the command line.
    if scenario.name == "lsp_rust" {
        cmd.arg(bench.fixture_root.join("src").join("main.rs"));
    } else if !scenario.file.is_empty() {
        cmd.arg(bench.data.join(scenario.file));
    }
    Ok((cmd, pdir))
}

fn mib(v: f64) -> String {
    format!("{:.2}", v / 1_048_576.0)
}

fn run_one(
    bench: &Bench,
    editor: &str,
    scenario: &Scenario,
    lsp: &str,
    rep: u32,
    out: &mut impl IoWrite,
    log: &mut impl IoWrite,
) -> Result<(), String> {
    let exe = find_exe(&bench.apps, editor, &bench.silens_exe);
    if !exe.exists() {
        return Err(format!("exe missing: {}", exe.display()));
    }
    let (mut cmd, pdir) = prep_command(bench, editor, scenario, lsp, rep, &exe)?;
    if editor == "silens"
        && let Some(renderer) = &bench.silens_renderer
    {
        // SILENS_RENDERER outranks the settings file for this single launch.
        cmd.env("SILENS_RENDERER", renderer);
    }
    let launch = Instant::now();
    let mut child = cmd.spawn().map_err(|e| format!("spawn {}: {e}", exe.display()))?;
    let pid = child.id();

    let lsp_on = scenario.name == "lsp_rust" && lsp == "on";
    let (checkpoints, samples, spacing): (&[u64], usize, u64) = if lsp_on {
        (&[1000, 5000, 12000, 20000, 35000], 2, 250)
    } else {
        (&[1000, 3000, 8000], 3, 120)
    };

    // Wait for a visible top-level window of the launched process.
    let mut window_ms: f64 = -1.0;
    let mut exited = false;
    while launch.elapsed() < Duration::from_millis(30_000) {
        if let Ok(Some(_)) = child.try_wait() {
            exited = true;
            break;
        }
        if window_visible(pid) {
            window_ms = launch.elapsed().as_secs_f64() * 1000.0;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut child_names: HashSet<String> = HashSet::new();
    let mut last_priv = -1.0f64;
    if !exited {
        'cp: for cp in checkpoints {
            while (launch.elapsed().as_millis() as u64) < *cp {
                if let Ok(Some(_)) = child.try_wait() {
                    exited = true;
                    break 'cp;
                }
                let rem = *cp - launch.elapsed().as_millis() as u64;
                std::thread::sleep(Duration::from_millis(rem.min(20).max(1)));
            }
            for s in 0..samples {
                if let Ok(Some(_)) = child.try_wait() {
                    exited = true;
                    break 'cp;
                }
                let snaps = snapshot();
                let pids = descendants(&snaps, pid);
                let at_ms = launch.elapsed().as_secs_f64() * 1000.0;
                let mut tree_ws = 0.0;
                let mut tree_priv = 0.0;
                let mut tree_peak = 0.0;
                let mut tree_cpu = 0.0;
                let mut tree_threads = 0u32;
                let mut main_ws = -1.0;
                let mut main_priv = -1.0;
                let mut main_peak = -1.0;
                let mut main_cpu = -1.0;
                let mut main_threads = 0u32;
                let mut child_parts: Vec<String> = Vec::new();
                for &p in &pids {
                    let snapinfo = snaps.iter().find(|x| x.pid == p);
                    let threads = snapinfo.map(|x| x.threads).unwrap_or(0);
                    tree_threads += threads;
                    if p == pid {
                        main_threads = threads;
                    }
                    if let Some(m) = unsafe { query_mem(p) } {
                        tree_ws += m.ws;
                        tree_priv += m.private;
                        tree_peak += m.peak_ws;
                        if m.cpu_ms >= 0.0 {
                            tree_cpu += m.cpu_ms;
                        }
                        if p == pid {
                            main_ws = m.ws;
                            main_priv = m.private;
                            main_peak = m.peak_ws;
                            main_cpu = m.cpu_ms;
                        } else {
                            let name = snapinfo
                                .map(|x| clean_name(&x.name))
                                .unwrap_or_else(|| "?".to_string());
                            child_names.insert(name.clone());
                            child_parts.push(format!(
                                "{name}:{p}:{:.1}:{:.1}",
                                m.ws / 1_048_576.0,
                                m.private / 1_048_576.0
                            ));
                        }
                    }
                }
                if main_priv >= 0.0 {
                    last_priv = main_priv;
                }
                let children = child_parts.join(";");
                let row = format!(
                    "{editor}\t{scenario}\t{lsp}\t{rep}\t{cp}\t{s}\t{at_ms:.0}\t{window_ms:.0}\t{pid}\t{main_ws}\t{main_priv}\t{main_peak}\t{main_cpu:.1}\t{tree_ws}\t{tree_priv}\t{tree_peak}\t{tree_cpu:.1}\t{tree_threads}\t{main_threads}\t{children}\n",
                    scenario = scenario.name,
                    main_ws = mib(main_ws),
                    main_priv = mib(main_priv),
                    main_peak = mib(main_peak),
                    tree_ws = mib(tree_ws),
                    tree_priv = mib(tree_priv),
                    tree_peak = mib(tree_peak),
                );
                out.write_all(row.as_bytes())
                    .map_err(|e| format!("write raw: {e}"))?;
                if s + 1 < samples {
                    std::thread::sleep(Duration::from_millis(spacing));
                }
            }
        }
    }
    let _ = out.flush();
    println!(
        "[{} {} {} r{}] window={}ms exited={} last_main_priv={:.1}MiB children=[{}]",
        editor,
        scenario.name,
        lsp,
        rep,
        window_ms,
        exited,
        last_priv / 1_048_576.0,
        {
            let mut v: Vec<String> = child_names.iter().cloned().collect();
            v.sort();
            v.join(" ")
        }
    );
    let _ = std::io::stdout().flush();
    let mut names: Vec<String> = child_names.into_iter().collect();
    names.sort();
    let logline = format!(
        "{editor}\t{}\t{lsp}\t{rep}\t{window_ms:.0}\t{exited}\t{}\n",
        scenario.name,
        names.join(";")
    );
    log.write_all(logline.as_bytes())
        .map_err(|e| format!("write log: {e}"))?;
    let _ = log.flush();
    kill_run(pid, &mut child);
    let _ = pdir;
    std::thread::sleep(Duration::from_millis(300));
    Ok(())
}

fn clean_name(n: &str) -> String {
    n.chars()
        .filter(|c| *c != '\t' && *c != ';' && *c != ':' && *c != '\n')
        .collect()
}

fn default_silens_exe() -> PathBuf {
    if let Some(p) = std::env::var_os("SILENS_EXE") {
        return PathBuf::from(p);
    }
    let cwd = std::env::current_dir().unwrap_or_default();
    let dist = cwd.join("dist").join("silens-0.2.1-windows-x64").join("silens.exe");
    if dist.exists() {
        return dist;
    }
    cwd.join("target").join("release").join("silens.exe")
}

fn default_rust_analyzer() -> PathBuf {
    if let Some(p) = std::env::var_os("RUST_ANALYZER") {
        return PathBuf::from(p);
    }
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".cargo")));
    if let Some(home) = home {
        let p = home.join("bin").join("rust-analyzer.exe");
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("rust-analyzer.exe")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut editors: Vec<String> = ["silens", "idetea", "lite", "winc", "ochrepad"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let mut scenarios: Vec<String> = SCENARIOS.iter().map(|s| s.name.to_string()).collect();
    let mut lsp_filter = "both".to_string();
    let mut reps: u32 = 3;
    let mut out_path: Option<PathBuf> = None;
    let mut log_path: Option<PathBuf> = None;
    let mut apps_src_opt: Option<PathBuf> = None;
    let mut data_opt: Option<PathBuf> = None;
    let mut silens_opt: Option<PathBuf> = None;
    let mut rust_analyzer_opt: Option<PathBuf> = None;
    let mut silens_renderer: Option<String> = None;
    let mut silens_facts = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let mut next = || {
            i += 1;
            args.get(i).cloned().unwrap_or_default()
        };
        match a {
            "--editors" => editors = next().split(',').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect(),
            "--scenarios" => scenarios = next().split(',').filter(|s| !s.is_empty()).map(|s| s.to_string()).collect(),
            "--lsp" => lsp_filter = next(),
            "--reps" => reps = next().parse().unwrap_or(3),
            "--out" => out_path = Some(PathBuf::from(next())),
            "--log" => log_path = Some(PathBuf::from(next())),
            "--apps-src" => apps_src_opt = Some(PathBuf::from(next())),
            "--data" => data_opt = Some(PathBuf::from(next())),
            "--silens" => silens_opt = Some(PathBuf::from(next())),
            "--rust-analyzer" => rust_analyzer_opt = Some(PathBuf::from(next())),
            "--silens-renderer" => {
                let value = next().trim().to_ascii_lowercase();
                if !matches!(value.as_str(), "auto" | "wgpu" | "glow" | "software") {
                    eprintln!("--silens-renderer expects auto, wgpu, glow or software");
                    std::process::exit(2);
                }
                silens_renderer = Some(value);
            }
            "--silens-facts" => silens_facts = true,
            "--help" | "-h" => {
                println!(
                    "usage: mem_monitor [--editors a,b] [--scenarios s1,s2] [--lsp off|on|both] [--reps N] [--out raw.tsv] [--log runs.tsv] [--apps-src DIR] [--data DIR] [--silens EXE] [--silens-renderer auto|wgpu|glow|software] [--silens-facts] [--rust-analyzer EXE]"
                );
                return;
            }
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
        i += 1;
    }

    let temp = std::env::var_os("TEMP").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Temp"));
    let real_appdata = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Users\Public"));
    let root = temp.join("silens-mem-bench");
    let old = temp.join("editor-fair-bench");
    let apps_src = apps_src_opt.unwrap_or_else(|| old.join("apps"));
    let data = data_opt.unwrap_or_else(|| old.join("work").join("data"));
    let silens_exe = silens_opt.unwrap_or_else(default_silens_exe);
    let rust_analyzer = rust_analyzer_opt.unwrap_or_else(default_rust_analyzer);
    let bench = Bench {
        root: root.clone(),
        data,
        apps: root.join("apps"),
        apps_src,
        out: out_path.unwrap_or_else(|| root.join("raw.tsv")),
        log_path: log_path.unwrap_or_else(|| root.join("runs.tsv")),
        fixture_root: PathBuf::new(),
        empty: root.join("work-empty"),
        real_appdata,
        silens_exe,
        rust_analyzer,
        silens_renderer,
        silens_facts,
    };
    if let Err(e) = bench.setup() {
        eprintln!("setup failed: {e}");
        std::process::exit(1);
    }
    // Discovered after directory creation.
    let fixture_root = strip_verbatim(
        fs::canonicalize(root.join("fixtures").join("rustapp")).unwrap_or_else(|_| root.clone()),
    );
    let mut bench = bench;
    bench.fixture_root = fixture_root;

    let raw_exists = bench.out.exists();
    let mut out = match fs::OpenOptions::new().create(true).append(true).open(&bench.out) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("cannot open raw output: {e}");
            return;
        }
    };
    if !raw_exists {
        let header = "editor\tscenario\tlsp\trep\tcheckpoint_ms\tsample_idx\tat_ms\twindow_ms\tmain_pid\tmain_ws_mib\tmain_private_mib\tmain_peak_ws_mib\tmain_cpu_ms\ttree_ws_mib\ttree_private_mib\ttree_peak_ws_mib\ttree_cpu_ms\ttree_threads\tmain_threads\tchildren\n";
        let _ = out.write_all(header.as_bytes());
    }
    let log_exists = bench.log_path.exists();
    let mut log = match fs::OpenOptions::new().create(true).append(true).open(&bench.log_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("cannot open log: {e}");
            return;
        }
    };
    if !log_exists {
        let _ = log.write_all(b"editor\tscenario\tlsp\trep\twindow_ms\texited\tchild_names\n");
    }

    let selected: Vec<&Scenario> = SCENARIOS
        .iter()
        .filter(|s| scenarios.iter().any(|n| n == s.name))
        .collect();
    if selected.is_empty() {
        eprintln!("no scenarios selected");
        return;
    }
    println!("bench root: {}", bench.root.display());
    println!("fixture root: {}", bench.fixture_root.display());
    println!(
        "editors: {} | scenarios: {} | lsp: {} | reps: {}",
        editors.join(","),
        scenarios.join(","),
        lsp_filter,
        reps
    );
    // Rotate editor and scenario order per repetition (as in the old bench).
    let mut failed = 0u32;
    for rep in 1..=reps {
        let mut ed_order: Vec<&String> = editors.iter().collect();
        let rot = ((rep as usize) - 1) % ed_order.len();
        ed_order.rotate_left(rot);
        let mut sc_order: Vec<&Scenario> = selected.clone();
        let rot = ((rep as usize) - 1) % sc_order.len();
        sc_order.rotate_left(rot);
        for ed in ed_order {
            for sc in &sc_order {
                let mut modes: Vec<&str> = Vec::new();
                for m in sc.lsp.split(',') {
                    match lsp_filter.as_str() {
                        "off" => {
                            if m == "off" {
                                modes.push("off");
                            }
                        }
                        "on" => {
                            if m == "on" {
                                modes.push("on");
                            }
                        }
                        _ => modes.push(m),
                    }
                }
                for mode in modes {
                    if let Err(e) = run_one(&bench, ed, sc, mode, rep, &mut out, &mut log) {
                        failed += 1;
                        eprintln!("[FAIL {} {} {} r{}] {}", ed, sc.name, mode, rep, e);
                    }
                }
            }
        }
        println!("=== repetition {rep} done ===");
        let _ = std::io::stdout().flush();
    }
    println!(
        "done: raw={} log={} failures={}",
        bench.out.display(),
        bench.log_path.display(),
        failed
    );
    std::process::exit(if failed == 0 { 0 } else { 3 });
}
