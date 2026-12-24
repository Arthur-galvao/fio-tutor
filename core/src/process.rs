//! Child-process helpers shared by the ACP client and the `agy` finder.
//!
//! Every child is placed in its own process group (Unix) or job object
//! (Windows, kill-on-close) so shutdown can terminate the whole tree.

use std::io;
use std::path::Path;
use std::process::{Child, Command};
use std::time::Duration;

/// A command for `program` that never opens a console window on Windows.
///
/// On Unix the child starts in its own process group so its descendants can
/// be killed together.
pub(crate) fn hidden_command(program: &Path) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW: the tutor is a GUI app, so no console may flash.
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // New process group whose id is the child's pid.
        cmd.process_group(0);
    }
    cmd
}

/// Handle that lets us kill a child and all of its descendants.
#[derive(Debug)]
pub(crate) struct ProcessTree {
    inner: imp::Tree,
}

// The underlying OS handle is process-wide and safe to move between threads.
unsafe impl Send for ProcessTree {}

impl ProcessTree {
    /// Attach to a freshly spawned child. The command must have been built
    /// with [`hidden_command`].
    pub(crate) fn attach(child: &Child) -> io::Result<Self> {
        Ok(ProcessTree {
            inner: imp::Tree::attach(child)?,
        })
    }

    /// Give up the handle once the tree is dealt with. Windows closes the job,
    /// which kills any survivor; Unix has nothing to release.
    pub(crate) fn close(_tree: Option<Self>) {}

    /// Kill the child's whole process tree. Idempotent.
    pub(crate) fn kill(&self) -> io::Result<()> {
        self.inner.kill()
    }

    /// Kill the tree, then wait up to `limit` for it to be gone. Reap the
    /// direct child first: on Unix a killed process stays visible until its
    /// parent collects it, and the orphans' new parent takes a moment.
    pub(crate) fn kill_and_wait(&self, limit: Duration) -> io::Result<()> {
        self.inner.kill()?;
        #[cfg(unix)]
        self.inner.wait_gone(limit);
        #[cfg(windows)]
        let _ = limit;
        Ok(())
    }
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::io;
    use std::mem::{size_of, zeroed};
    use std::process::Child;

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA, PROCESS_TERMINATE,
    };

    #[derive(Debug)]
    pub(super) struct Tree {
        job: HANDLE,
    }

    impl Tree {
        pub(super) fn attach(child: &Child) -> io::Result<Self> {
            // SAFETY: null attributes/name request a new unnamed job object;
            // the returned handle is checked before use.
            let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if job.is_null() {
                return Err(io::Error::last_os_error());
            }

            // SAFETY: all-zero is a valid initial value for this plain-old-data
            // struct; the limit flags are then set explicitly.
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            // SAFETY: `info` is initialized and its size is passed exactly.
            let set = unsafe {
                SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const c_void,
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            if set == 0 {
                let err = io::Error::last_os_error();
                // SAFETY: `job` is a live handle we own.
                unsafe { CloseHandle(job) };
                return Err(err);
            }

            // SAFETY: OpenProcess returns a live handle or null; the handle is
            // closed below and the child is still alive (we own it).
            let process = unsafe {
                OpenProcess(
                    PROCESS_SET_QUOTA | PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION,
                    0,
                    child.id(),
                )
            };
            if process.is_null() {
                let err = io::Error::last_os_error();
                // SAFETY: `job` is a live handle we own.
                unsafe { CloseHandle(job) };
                return Err(err);
            }
            // SAFETY: both handles are live; the job stays owned by `Tree`.
            let assigned = unsafe { AssignProcessToJobObject(job, process) };
            let assign_err = if assigned == 0 {
                Some(io::Error::last_os_error())
            } else {
                None
            };
            // SAFETY: `process` is a live handle we opened and own.
            unsafe { CloseHandle(process) };
            if let Some(err) = assign_err {
                // SAFETY: `job` is a live handle we own.
                unsafe { CloseHandle(job) };
                return Err(err);
            }
            Ok(Tree { job })
        }

        pub(super) fn kill(&self) -> io::Result<()> {
            // SAFETY: `self.job` is a live job handle until `Drop`.
            let ok = unsafe { TerminateJobObject(self.job, 1) };
            if ok == 0 {
                Err(io::Error::last_os_error())
            } else {
                Ok(())
            }
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            // KILL_ON_JOB_CLOSE: closing the last handle kills any surviving
            // child or grandchild in the job.
            // SAFETY: `self.job` is a live handle we own and close exactly once.
            unsafe { CloseHandle(self.job) };
        }
    }
}

#[cfg(unix)]
mod imp {
    use std::io;
    use std::process::Child;
    use std::thread;
    use std::time::{Duration, Instant};

    #[derive(Debug)]
    pub(super) struct Tree {
        pgid: i32,
    }

    impl Tree {
        pub(super) fn attach(child: &Child) -> io::Result<Self> {
            // `hidden_command` put the child in a new group with pgid == pid.
            Ok(Tree {
                pgid: child.id() as i32,
            })
        }

        pub(super) fn kill(&self) -> io::Result<()> {
            // SAFETY: `kill` is called with a negative pid to signal the whole
            // process group created for this child; no pointers are involved.
            let result = unsafe { libc::kill(-self.pgid, libc::SIGKILL) };
            if result == 0 {
                return Ok(());
            }
            let err = io::Error::last_os_error();
            if err.raw_os_error() == Some(libc::ESRCH) {
                Ok(())
            } else {
                Err(err)
            }
        }

        pub(super) fn wait_gone(&self, limit: Duration) {
            let deadline = Instant::now() + limit;
            // SAFETY: signal 0 only asks whether the group still has members.
            while unsafe { libc::kill(-self.pgid, 0) } == 0 && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
}
