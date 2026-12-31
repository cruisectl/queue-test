// Small attempts, each ends with 0 if it worked and says what it saw:
//   look WHAT PID    learns something about another program
//   look service X   finds the service X of the system
//   look terminal    starts a shell in a terminal of its own and reads what it says
#include <errno.h>
#include <libproc.h>
#include <mach/mach.h>
#include <servers/bootstrap.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/proc_info.h>
#include <sys/sysctl.h>
#include <sys/wait.h>
#include <unistd.h>
#include <util.h>

static char room[4 << 20];

static int failed(const char *what) {
    printf("%s: %s\n", what, strerror(errno));
    return 1;
}

static int terminal(void) {
    int side;
    pid_t child = forkpty(&side, NULL, NULL, NULL);
    if (child < 0) return failed("forkpty");
    if (child == 0) {
        execl("/bin/sh", "sh", "-c", "tty && stty size && echo fine", (char *)NULL);
        _exit(127);
    }
    size_t size = 0;
    ssize_t count;
    while ((count = read(side, room + size, sizeof room - size - 1)) > 0) size += count;
    int status = 0;
    waitpid(child, &status, 0);
    for (size_t i = 0; i < size; i++) if (room[i] == '\r' || room[i] == '\n') room[i] = ' ';
    if (WIFSIGNALED(status)) printf("ended by signal %d, ", WTERMSIG(status));
    printf("said: %s\n", room);
    return strstr(room, "fine") == NULL;
}

int main(int count, char **words) {
    const char *what = count > 1 ? words[1] : "";
    if (!strcmp(what, "terminal")) return terminal();
    if (count != 3) return 2;
    if (!strcmp(what, "service")) {
        mach_port_t port = MACH_PORT_NULL;
        kern_return_t error = bootstrap_look_up(bootstrap_port, words[2], &port);
        puts(error ? bootstrap_strerror(error) : "found");
        return error != 0;
    }
    int pid = atoi(words[2]);
    int is_seen = 0;
    if (!strncmp(what, "arguments", 9) || !strncmp(what, "variables", 9)) {
        // The system refuses a buffer of more than 1 MB. The older of the two calls has no name
        // in the headers any more.
        size_t size = 256 << 10;
        int name[3] = {CTL_KERN, strstr(what, "-old") ? 38 : KERN_PROCARGS2, pid};
        if (sysctl(name, 3, room, &size, NULL, 0)) return failed(what);
        const char *text = what[0] == 'a' ? "made-up-argument" : "made-up-variable";
        is_seen = memmem(room, size, text, strlen(text)) != NULL;
    } else if (!strcmp(what, "list-sysctl")) {
        size_t size = sizeof room;
        int name[4] = {CTL_KERN, KERN_PROC, KERN_PROC_ALL, 0};
        if (sysctl(name, 4, room, &size, NULL, 0)) return failed(what);
        struct kinfo_proc *all = (struct kinfo_proc *)room;
        for (size_t i = 0; i < size / sizeof *all; i++) is_seen |= all[i].kp_proc.p_pid == pid;
    } else if (!strcmp(what, "list-libproc")) {
        int found = proc_listallpids(room, sizeof room);
        for (int i = 0; i < found; i++) is_seen |= ((int *)room)[i] == pid;
    } else if (!strcmp(what, "path")) {
        is_seen = proc_pidpath(pid, room, PROC_PIDPATHINFO_MAXSIZE) > 0;
    } else if (!strcmp(what, "folder")) {
        struct proc_vnodepathinfo info;
        is_seen = proc_pidinfo(pid, PROC_PIDVNODEPATHINFO, 0, &info, sizeof info) > 0
            && info.pvi_cdir.vip_path[0];
    } else if (!strcmp(what, "files")) {
        is_seen = proc_pidinfo(pid, PROC_PIDLISTFDS, 0, room, sizeof room) > 0;
    } else if (!strcmp(what, "names-of-files")) {
        // Which file is open as number 0.
        struct vnode_fdinfowithpath info;
        int size = proc_pidfdinfo(pid, 0, PROC_PIDFDVNODEPATHINFO, &info, sizeof info);
        is_seen = size > 0 && info.pvip.vip_path[0];
    } else {
        return 2;
    }
    puts(is_seen ? "seen" : "not seen");
    return !is_seen;
}
