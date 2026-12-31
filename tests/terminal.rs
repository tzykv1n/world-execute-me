#![cfg(target_os="linux")]
use std::os::fd::{FromRawFd, AsRawFd};
fn modes(file: &File) -> (libc::tcflag_t, libc::tcflag_t) {
    let mut t = std::mem::MaybeUninit::uninit();
    // SAFETY: tcgetattr initializes the struct on success.
    unsafe {
        assert_eq!(libc::tcgetattr(file.as_raw_fd(),t.as_mut_ptr()),0);
        let value: libc::termios = t.assume_init();
        (value.c_iflag, value.c_lflag)
    }
}
fn resize(file: &File, ws_col: u16, ws_row: u16) {
    let size = libc::winsize { ws_col, ws_row, ws_xpixel: 0, ws_ypixel: 0 };
    // SAFETY: TIOCSWINSZ reads one valid winsize on our private PTY.
    assert_eq!(unsafe{libc::ioctl(file.as_raw_fd(),libc::TIOCSWINSZ,&size)},0)
}
use std::{
    fs::File, io::{Read, Write},
    process::Command, time::{Instant, Duration},
};
fn exercise(signal: bool, rescue: bool) {
    let (mut m, mut s) = (-1, -1);
    // SAFETY: distinct writable output descriptors, optional arguments null.
    // Each descriptor is transferred exactly once after openpty succeeds.
    let (mut master, slave) =
        unsafe {
            assert_eq!(libc::openpty(&mut m,&mut
            s,std::ptr::null_mut(),std::ptr::null(),std::ptr::null()),0);
            for fd in [m, s] {
                assert_eq!(libc::fcntl(fd,libc::F_SETFD,libc::FD_CLOEXEC),0)
            }
            (File::from_raw_fd(m), File::from_raw_fd(s))
        };
    let before = modes(&slave);
    resize(&slave, 100, 30);
    let mut child =
        Command::new("setsid").args(["--ctty",
                                    env!("CARGO_BIN_EXE_world-execute-me"), "--mute",
                                    "--no-desktop-theme"]).args(if rescue {vec!["--seek-ms","212303"]} else {vec![]}).stdin(slave.try_clone().unwrap()).stdout(slave.try_clone().unwrap()).spawn().unwrap();
    let mut output = Vec::new();
    let mut reader = master.try_clone().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let task =
        std::thread::spawn(move ||
                {
                    let mut chunk = [0; 8192];
                    while let Ok(n) = reader.read(&mut chunk) {
                        if n == 0 { break }
                        if !rescue && output.is_empty() { let _ = tx.send(()); }
                        let prev=output.len();
                    output.extend_from_slice(&chunk[..n]);
                    if rescue && output[prev.saturating_sub(15)..].windows(15).any(|v|v==b"grub rescue> me") {
                        let _ = tx.send(());
                    }
                    }
                    output
                });
    rx.recv_timeout(Duration::from_secs(20)).unwrap();
    if rescue {
        if !signal {std::thread::sleep(Duration::from_secs(9))}
        assert!(child.try_wait().unwrap().is_none());
    }
    resize(&slave, 80, 24);
    if signal {
        assert!(Command::new("kill").arg("-TERM").arg(child.id().to_string()).status().unwrap().success());
    } else { master.write_all(if rescue {b"\r"} else {b"q"}).unwrap() }
    let now = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if now.elapsed() > Duration::from_secs(3) {
            let _ = child.kill();
            panic!("exit deadline exceeded")
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(child.wait().unwrap().success());
    assert_eq!(before,modes(&slave));
    drop(slave);
    drop(child);
    let data = task.join().unwrap();
    let output = String::from_utf8_lossy(&data);
    assert!(output.contains("\x1b[?1049h")&&output.contains("\x1b[?1049l")&&output.contains("\x1b[?25h"));
}
#[test]
fn termination_restores_terminal() { exercise(true,false) }
#[test]
fn emergency_exit_restores_terminal() { exercise(false,false) }

#[test]
fn rescue_waits_for_enter() { exercise(false,true) }
#[test]
fn rescue_interrupt_restores_terminal() { exercise(true,true) }
