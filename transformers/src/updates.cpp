// Updates (TODO 104): updates.h has the long form.

#if !defined(_WIN32) && !defined(_GNU_SOURCE)
#define _GNU_SOURCE
#endif

#include "updates.h"

#include "guest_code.h"
#include "install_layout.h"
#include "tf_version.h"
#include "update_web.h"

#include "ps2_runtime.h"
#include "runtime/ee_scheduler.h"
#include "runtime/ps2_settings.h"

#if defined(PS2X_ENABLE_DEBUG_UI)
#include "imgui.h"
#include "menu_style.h"
#endif

#include <algorithm>
#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <filesystem>
#include <fstream>
#include <functional>
#include <iterator>
#include <mutex>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

#if defined(_WIN32)
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#else
#include <cerrno>
#include <csignal>
#include <fcntl.h>
#include <poll.h>
#include <spawn.h>
#include <sys/wait.h>
#include <unistd.h>
extern char **environ;
#endif

namespace fs = std::filesystem;

namespace updates
{
    namespace
    {
        using Clock = std::chrono::steady_clock;

        // ---------------------------------------------------------------------------------
        // Where things are.

        fs::path exeDir()
        {
#if defined(_WIN32)
            std::wstring buffer(32768, L'\0');
            const DWORD n = GetModuleFileNameW(nullptr, buffer.data(), static_cast<DWORD>(buffer.size()));
            buffer.resize(n);
            return fs::path(buffer).parent_path();
#else
            std::error_code ec;
            return fs::read_symlink("/proc/self/exe", ec).parent_path();
#endif
        }

        // An installed copy under git, with the updater at the game's top or in its port folder.
        bool isRepo(const fs::path &dir)
        {
            std::error_code ec;
#if defined(_WIN32)
            if (!fs::exists(dir / "update.ps1", ec) || !fs::exists(dir / ".git", ec))
                return false;
            return fs::is_directory(dir / "port", ec) || (fs::exists(dir / "build.ps1", ec) && fs::is_directory(dir / "transformers", ec));
#else
            if (!fs::exists(dir / ".git", ec))
                return false;
            return (fs::exists(dir / "update.sh", ec) && fs::is_directory(dir / "transformers", ec)) ||
                   (fs::exists(dir / "port" / "update.sh", ec) && fs::is_directory(dir / "port" / "transformers", ec));
#endif
        }

        // The copy the game was built in (its exe is under out\build\... of the game's folder), or
        // TF_UPDATE_REPO's.
        const fs::path &repoRoot()
        {
            static const fs::path root = []() -> fs::path
            {
#if defined(_WIN32)
                if (const char *env = std::getenv("TF_UPDATE_REPO"); env && *env)
                    return isRepo(env) ? fs::path(env) : fs::path();
#else
                if (const char *env = std::getenv("TF_UPDATE_REPO"); env && *env)
                {
                    std::error_code ec;
                    const fs::path dir = fs::absolute(env, ec);
                    return !ec && isRepo(dir) ? dir : fs::path();
                }
#endif
                fs::path dir = exeDir();
                for (int i = 0; i < 10 && !dir.empty(); ++i)
                {
                    if (isRepo(dir))
                        return dir;
                    if (dir == dir.parent_path())
                        break;
                    dir = dir.parent_path();
                }
                return {};
            }();
            return root;
        }

        // The game's folder (its own states\, settings.ini): the copy's port\ or the copy itself,
        // else the checkout the exe was built in, else the working folder.
        const fs::path &portRoot()
        {
            static const fs::path root = []() -> fs::path
            {
                std::error_code pec;
                if (!repoRoot().empty())
                    return fs::is_directory(repoRoot() / "port", pec) ? repoRoot() / "port" : repoRoot();
                std::error_code ec;
                fs::path dir = exeDir();
                for (int i = 0; i < 10 && !dir.empty(); ++i)
                {
#if defined(_WIN32)
                    if (fs::exists(dir / "build.ps1", ec) && fs::is_directory(dir / "transformers", ec))
#else
                    if (fs::exists(dir / "build.sh", ec) && fs::is_directory(dir / "transformers", ec))
#endif
                        return dir;
                    if (dir == dir.parent_path())
                        break;
                    dir = dir.parent_path();
                }
                return fs::current_path(ec);
            }();
            return root;
        }

        fs::path statesDir() { return portRoot() / "states"; }
        fs::path resumeState() { return statesDir() / "update_resume.ps2state"; }
        fs::path resumeMarker() { return statesDir() / "update_resume.json"; }
        fs::path resumeAttempt() { return statesDir() / "update_resume.attempt.json"; }
        fs::path updateResult() { return statesDir() / "update_result.txt"; } // (update.ps1 writes it)
        // The branch the player's own changes were committed to before an update (update.ps1 or
        // tfa-setup.exe write it: TODO 111), read and deleted at the next start.
        fs::path updateKept() { return statesDir() / "update_kept.txt"; }
        // (TODO 426) "Start the game when the update is done": {"start_game": false} when unticked. The setup's update
        // window writes it too; update.ps1 / update.sh read it when the update ends. Missing or unreadable: ticked.
        fs::path updateOptions() { return statesDir() / "update_options.json"; }

        bool readStartGameAfterUpdate()
        {
            std::ifstream in(updateOptions(), std::ios::binary);
            if (!in)
                return true;
            std::string text((std::istreambuf_iterator<char>(in)), std::istreambuf_iterator<char>());
            text.erase(std::remove_if(text.begin(), text.end(), [](unsigned char c) { return c == ' ' || c == '\t' || c == '\r' || c == '\n'; }),
                       text.end());
            return text.find("\"start_game\":false") == std::string::npos;
        }

        // "" when saved, else why not.
        std::string writeStartGameAfterUpdate(bool on)
        {
            std::error_code ec;
            fs::create_directories(statesDir(), ec);
            const fs::path file = updateOptions(), tmp = statesDir() / "update_options.json.tmp";
            {
                std::ofstream out(tmp, std::ios::binary | std::ios::trunc);
                out << "{\n    \"start_game\":  " << (on ? "true" : "false") << "\n}\n";
                if (!out)
                    return "Could not save the choice (" + file.string() + ")";
            }
            fs::rename(tmp, file, ec);
            if (ec)
            {
                fs::remove(tmp, ec);
                return "Could not save the choice (" + file.string() + ")";
            }
            return {};
        }

        // (transformers/version.cmake: "install" once setup.ps1 / setup.sh wrote .setup.json; a development checkout
        // never checks for updates)
        bool installed() { return std::strcmp(TF_VERSION_KIND, "install") == 0 || std::getenv("TF_UPDATE_REPO") != nullptr; }

        std::string shortHash(const std::string &h) { return h.substr(0, std::min<size_t>(h.size(), 7)); }

        std::string hex64(uint64_t v)
        {
            char text[24];
            std::snprintf(text, sizeof(text), "%016llx", static_cast<unsigned long long>(v));
            return text;
        }

#if defined(_WIN32)
        std::wstring widen(const std::string &s)
        {
            if (s.empty())
                return {};
            const int n = MultiByteToWideChar(CP_UTF8, 0, s.data(), static_cast<int>(s.size()), nullptr, 0);
            std::wstring w(static_cast<size_t>(std::max(n, 0)), L'\0');
            if (n > 0)
                MultiByteToWideChar(CP_UTF8, 0, s.data(), static_cast<int>(s.size()), w.data(), n);
            return w;
        }
#endif

        void removeQuietly(const fs::path &p)
        {
            std::error_code ec;
            fs::remove(p, ec);
        }

        // ---------------------------------------------------------------------------------
        // Environments and processes.

#if defined(_WIN32)
        std::vector<std::wstring> g_launchEnvironment;

        std::vector<std::wstring> currentEnvironment()
        {
            std::vector<std::wstring> out;
            if (LPWCH block = GetEnvironmentStringsW())
            {
                for (const wchar_t *p = block; *p; p += wcslen(p) + 1)
                    out.emplace_back(p);
                FreeEnvironmentStringsW(block);
            }
            return out;
        }

        std::wstring nameOf(const std::wstring &variable)
        {
            return variable.substr(0, variable.find(L'=', 1)); // ("=C:=C:\..." names start with '=')
        }

        void setVariable(std::vector<std::wstring> &env, const std::wstring &name, const std::wstring &value)
        {
            env.erase(std::remove_if(env.begin(), env.end(), [&](const std::wstring &v)
                                     { return _wcsicmp(nameOf(v).c_str(), name.c_str()) == 0; }),
                      env.end());
            if (!value.empty())
                env.push_back(name + L"=" + value);
        }

        std::wstring environmentBlock(std::vector<std::wstring> env)
        {
            std::sort(env.begin(), env.end(), [](const std::wstring &a, const std::wstring &b)
                      { return CompareStringOrdinal(nameOf(a).c_str(), -1, nameOf(b).c_str(), -1, TRUE) == CSTR_LESS_THAN; });
            std::wstring block;
            for (const std::wstring &v : env)
            {
                block += v;
                block.push_back(L'\0');
            }
            block.push_back(L'\0');
            return block;
        }

        // What the updater (and the game it starts again) gets: the environment the game was started
        // with, without what would make the next start load or save something of its own.
        std::vector<std::wstring> childEnvironment()
        {
            std::vector<std::wstring> env = g_launchEnvironment.empty() ? currentEnvironment() : g_launchEnvironment;
            for (const wchar_t *name : {L"PS2X_LOAD_STATE", L"PS2X_LOAD_STATE_TICK", L"PS2X_RESTART_STATE", L"PS2X_SAVE_STATE",
                                        L"PS2X_SAVE_STATE_TICK", L"PS2X_SETTINGS_RESTART", L"TF_UPDATE_TEST", L"TF_RESUME_FAILED"})
                setVariable(env, name, L"");
            return env;
        }

        std::wstring quoted(const fs::path &p) { return L"\"" + p.wstring() + L"\""; }
#else
        std::vector<std::string> g_launchEnvironment;

        std::vector<std::string> currentEnvironment()
        {
            std::vector<std::string> out;
            for (char **p = environ; p && *p; ++p)
                out.emplace_back(*p);
            return out;
        }

        void setVariable(std::vector<std::string> &env, const std::string &name, const std::string &value)
        {
            env.erase(std::remove_if(env.begin(), env.end(), [&](const std::string &v)
                                     { return v.size() > name.size() && v.compare(0, name.size(), name) == 0 && v[name.size()] == '='; }),
                      env.end());
            if (!value.empty())
                env.push_back(name + "=" + value);
        }

        std::vector<std::string> childEnvironment()
        {
            std::vector<std::string> env = g_launchEnvironment.empty() ? currentEnvironment() : g_launchEnvironment;
            for (const char *name : {"PS2X_LOAD_STATE", "PS2X_LOAD_STATE_TICK", "PS2X_RESTART_STATE", "PS2X_SAVE_STATE",
                                     "PS2X_SAVE_STATE_TICK", "PS2X_SETTINGS_RESTART", "TF_UPDATE_TEST", "TF_RESUME_FAILED"})
                setVariable(env, name, "");
            return env;
        }

        std::vector<char *> pointers(const std::vector<std::string> &strings)
        {
            std::vector<char *> result;
            result.reserve(strings.size() + 1);
            for (const std::string &s : strings)
                result.push_back(const_cast<char *>(s.c_str()));
            result.push_back(nullptr);
            return result;
        }
#endif

        struct Ran
        {
            bool started = false;
            bool timedOut = false;
#if defined(_WIN32)
            DWORD code = 0;
#else
            int code = 1;
#endif
            std::string out; // stdout and stderr together
        };

        // A program run hidden, its output read, killed after `timeout`.
#if defined(_WIN32)
        Ran runHidden(const std::wstring &commandLine, const std::vector<std::wstring> &environment, std::chrono::seconds timeout)
        {
            Ran r;
            SECURITY_ATTRIBUTES sa{sizeof(sa), nullptr, TRUE};
            HANDLE readEnd = nullptr, writeEnd = nullptr;
            if (!CreatePipe(&readEnd, &writeEnd, &sa, 0))
                return r;
            SetHandleInformation(readEnd, HANDLE_FLAG_INHERIT, 0);
            STARTUPINFOW si{};
            si.cb = sizeof(si);
            si.dwFlags = STARTF_USESTDHANDLES | STARTF_USESHOWWINDOW;
            si.wShowWindow = SW_HIDE;
            si.hStdInput = nullptr;
            si.hStdOutput = writeEnd;
            si.hStdError = writeEnd;
            PROCESS_INFORMATION pi{};
            std::vector<wchar_t> command(commandLine.begin(), commandLine.end());
            command.push_back(L'\0');
            std::wstring block = environmentBlock(environment);
            if (!CreateProcessW(nullptr, command.data(), nullptr, nullptr, TRUE, CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
                                block.data(), nullptr, &si, &pi))
            {
                CloseHandle(readEnd);
                CloseHandle(writeEnd);
                return r;
            }
            r.started = true;
            CloseHandle(writeEnd);
            CloseHandle(pi.hThread);
            const auto until = Clock::now() + timeout;
            char buffer[4096];
            for (;;)
            {
                DWORD available = 0;
                if (PeekNamedPipe(readEnd, nullptr, 0, nullptr, &available, nullptr) && available > 0)
                {
                    DWORD got = 0;
                    if (ReadFile(readEnd, buffer, std::min<DWORD>(available, sizeof(buffer)), &got, nullptr) && got > 0)
                        r.out.append(buffer, got);
                    continue;
                }
                if (WaitForSingleObject(pi.hProcess, 50) == WAIT_OBJECT_0)
                {
                    // (what it wrote last)
                    DWORD got = 0;
                    while (PeekNamedPipe(readEnd, nullptr, 0, nullptr, &available, nullptr) && available > 0 &&
                           ReadFile(readEnd, buffer, std::min<DWORD>(available, sizeof(buffer)), &got, nullptr) && got > 0)
                        r.out.append(buffer, got);
                    break;
                }
                if (Clock::now() > until)
                {
                    TerminateProcess(pi.hProcess, 1);
                    WaitForSingleObject(pi.hProcess, 2000);
                    r.timedOut = true;
                    break;
                }
            }
            GetExitCodeProcess(pi.hProcess, &r.code);
            CloseHandle(pi.hProcess);
            CloseHandle(readEnd);
            return r;
        }
#else
        Ran runHidden(const std::vector<std::string> &args, const std::vector<std::string> &environment, std::chrono::seconds timeout)
        {
            Ran r;
            int fds[2];
            if (pipe2(fds, O_CLOEXEC) != 0)
                return r;
            // Keep the pipe away from standard descriptors, even if the game inherited them closed.
            for (int &fd : fds)
            {
                if (fd <= STDERR_FILENO)
                {
                    const int copy = fcntl(fd, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
                    if (copy < 0)
                    {
                        close(fds[0]);
                        close(fds[1]);
                        return r;
                    }
                    close(fd);
                    fd = copy;
                }
            }
            const int flags = fcntl(fds[0], F_GETFL);
            if (flags < 0 || fcntl(fds[0], F_SETFL, flags | O_NONBLOCK) < 0)
            {
                close(fds[0]);
                close(fds[1]);
                return r;
            }
            posix_spawn_file_actions_t actions;
            int error = posix_spawn_file_actions_init(&actions);
            if (error != 0)
            {
                close(fds[0]);
                close(fds[1]);
                return r;
            }
            error = posix_spawn_file_actions_addopen(&actions, STDIN_FILENO, "/dev/null", O_RDONLY, 0);
            if (!error) error = posix_spawn_file_actions_adddup2(&actions, fds[1], STDOUT_FILENO);
            if (!error) error = posix_spawn_file_actions_adddup2(&actions, fds[1], STDERR_FILENO);
            if (!error) error = posix_spawn_file_actions_addclose(&actions, fds[0]);
            if (!error) error = posix_spawn_file_actions_addclose(&actions, fds[1]);
            std::vector<char *> argv = pointers(args), env = pointers(environment);
            pid_t pid = 0;
            if (!error)
                error = posix_spawnp(&pid, argv[0], &actions, nullptr, argv.data(), env.data());
            posix_spawn_file_actions_destroy(&actions);
            close(fds[1]);
            if (error)
            {
                close(fds[0]);
                return r;
            }
            r.started = true;
            const auto until = Clock::now() + timeout;
            bool readOpen = true;
            char buffer[4096];
            for (;;)
            {
                const ssize_t got = readOpen ? read(fds[0], buffer, sizeof(buffer)) : 0;
                if (got > 0)
                    r.out.append(buffer, static_cast<size_t>(got));
                else if (got == 0 || (errno != EAGAIN && errno != EWOULDBLOCK && errno != EINTR))
                    readOpen = false;
                int status = 0;
                const pid_t waited = waitpid(pid, &status, WNOHANG);
                if (waited == pid)
                {
                    while (readOpen && Clock::now() < until)
                    {
                        const ssize_t n = read(fds[0], buffer, sizeof(buffer));
                        if (n > 0)
                            r.out.append(buffer, static_cast<size_t>(n));
                        else if (n < 0 && errno == EINTR)
                            continue;
                        else
                            break;
                    }
                    r.code = WIFEXITED(status) ? WEXITSTATUS(status) : WIFSIGNALED(status) ? 128 + WTERMSIG(status) : 1;
                    break;
                }
                if (waited < 0 && errno != EINTR)
                    break;
                const auto now = Clock::now();
                if (now >= until)
                {
                    kill(pid, SIGKILL);
                    while (waitpid(pid, &status, 0) < 0 && errno == EINTR) {}
                    r.timedOut = true;
                    r.code = 128 + SIGKILL;
                    break;
                }
                if (got > 0)
                    continue;
                pollfd pfd{readOpen ? fds[0] : -1, POLLIN, 0};
                const auto remaining = std::chrono::duration_cast<std::chrono::milliseconds>(until - now).count();
                poll(&pfd, 1, static_cast<int>(std::clamp<decltype(remaining)>(remaining, 1, 50)));
            }
            close(fds[0]);
            return r;
        }
#endif

        std::string trimmed(std::string s)
        {
            while (!s.empty() && (s.back() == '\n' || s.back() == '\r' || s.back() == ' '))
                s.pop_back();
            size_t start = 0;
            while (start < s.size() && (s[start] == ' ' || s[start] == '\n' || s[start] == '\r'))
                ++start;
            return s.substr(start);
        }

        std::string lastLine(const std::string &s)
        {
            const std::string t = trimmed(s);
            const size_t at = t.find_last_of('\n');
            return trimmed(at == std::string::npos ? t : t.substr(at + 1));
        }

        // git in the copy, hidden, never asking for anything.
        Ran git(const std::string &args, std::chrono::seconds timeout = std::chrono::seconds(60))
        {
#if defined(_WIN32)
            std::vector<std::wstring> env = currentEnvironment();
            setVariable(env, L"GIT_TERMINAL_PROMPT", L"0");
            setVariable(env, L"GCM_INTERACTIVE", L"never");
            setVariable(env, L"GIT_ASKPASS", L"");
            setVariable(env, L"SSH_ASKPASS", L"");
            if (!std::getenv("GIT_SSH_COMMAND"))
                setVariable(env, L"GIT_SSH_COMMAND", L"ssh -o BatchMode=yes");
            return runHidden(L"git -C " + quoted(repoRoot()) + L" " + widen(args), env, timeout);
#else
            std::vector<std::string> env = currentEnvironment();
            setVariable(env, "GIT_TERMINAL_PROMPT", "0");
            setVariable(env, "GCM_INTERACTIVE", "never");
            setVariable(env, "GIT_ASKPASS", "");
            setVariable(env, "SSH_ASKPASS", "");
            if (!std::getenv("GIT_SSH_COMMAND"))
                setVariable(env, "GIT_SSH_COMMAND", "ssh -o BatchMode=yes");
            std::vector<std::string> command{"git", "-C", repoRoot().string()};
            std::istringstream words(args);
            for (std::string word; words >> word;)
                command.push_back(std::move(word));
            return runHidden(command, env, timeout);
#endif
        }

        // A version's number (TODO 111): "0.1.3" from the VERSION file a commit of the copy has
        // (VERSION in the game's folder); "" for a commit from before the file, or one that does not
        // read as a number.
        bool isVersionName(const std::string &v)
        {
            int dots = 0;
            bool digit = false;
            for (char ch : v)
            {
                if (ch == '.')
                {
                    if (!digit)
                        return false;
                    ++dots;
                    digit = false;
                }
                else if (ch >= '0' && ch <= '9')
                    digit = true;
                else
                    return false;
            }
            return dots == 2 && digit;
        }

        std::string versionAt(const std::string &commit)
        {
            if (commit.empty() || repoRoot().empty())
                return {};
            // (the game's folder in the repository: "" for a clone of the game's own, "port/" for one holding it)
            const std::string folder = portRoot() == repoRoot() ? "" : "port/";
            Ran r = git("show " + commit + ":" + folder + "VERSION");
            const std::string v = trimmed(r.out);
            return r.code == 0 && isVersionName(v) ? v : std::string();
        }

        // "v0.1.3" when there is a number, else the commit's short code.
        std::string displayName(const std::string &name, const std::string &commit)
        {
            return name.empty() ? shortHash(commit) : "v" + name;
        }

        // The version bump's own commit ("version 0.1.3", sync_home.ps1): bookkeeping, not a change.
        bool isVersionBump(const std::string &subject)
        {
            return subject.rfind("version ", 0) == 0 && isVersionName(subject.substr(8));
        }

        // A "key": "value" pair's value in a small JSON file (.setup.json, the resume marker).
        std::string field(const std::string &text, const char *key)
        {
            const std::string k = std::string("\"") + key + "\"";
            size_t at = text.find(k);
            if (at == std::string::npos)
                return {};
            at = text.find('"', text.find(':', at + k.size()) + 1);
            const size_t end = at == std::string::npos ? std::string::npos : text.find('"', at + 1);
            return end == std::string::npos ? std::string() : text.substr(at + 1, end - at - 1);
        }

        // ---------------------------------------------------------------------------------
        // The check.

        enum class Status
        {
            NotChecked,
            Checking,
            UpToDate,
            Available,
            Failed,
            NotInstalled, // a development checkout, or no copy of the repository found
        };

        struct Check
        {
            Status status = Status::NotChecked;
            std::string branch;
            std::string latest;               // origin/<branch>'s commit
            std::string latestName;           // its number (port/VERSION), "" before the file
            int count = 0;                    // commits the build does not have
            std::vector<std::string> changes; // "hash subject", newest first
            std::string forecast;             // (TODO 425) "This update rebuilds ...": how much, on this PC ("" not known)
            std::string error;
            std::time_t at = 0;
            bool web = false; // asked GitHub over HTTPS: git could not be started (update_web.h)
        };

        std::mutex g_checkLock;
        Check g_check;
        std::condition_variable g_wake;
        std::atomic<bool> g_checkNow{false};
        std::atomic<bool> g_auto{true};

        std::string setUpAtOfCopy()
        {
            std::ifstream in(repoRoot() / ".setup.json");
            std::stringstream text;
            text << in.rdbuf();
            return field(text.str(), "SetUpAt");
        }

        // The keeping-out of the bookkeeping commits, for both checks.
        void addChanges(Check &c, const std::vector<std::string> &lines)
        {
            for (std::string line : lines)
            {
                if (c.changes.size() >= 15)
                    break;
                line = trimmed(line);
                const size_t tab = line.find('\t');
                if (tab == std::string::npos)
                    continue;
                const std::string subject = line.substr(tab + 1);
                if (subject.rfind("port: sync from the working copy", 0) == 0 || isVersionBump(subject)) // (bookkeeping)
                    continue;
                c.changes.push_back(line.substr(0, tab) + "  " + subject);
            }
        }

        // Git cannot be started (the game under Proton / Wine, where the system's git is a Linux
        // program; or no Git on this PC): GitHub is asked over HTTPS instead.
        void runWebCheck(Check &c)
        {
            c.web = true;
            update_web::Repo repo;
            std::string error;
            if (!update_web::readRepo(repoRoot(), repo, error))
            {
                c.status = Status::Failed;
                c.error = error;
                return;
            }
            c.branch = repo.branch;
            const std::string folder = portRoot() == repoRoot() ? "" : "port/";
            const update_web::Result w = update_web::check(repo, TF_VERSION_COMMIT, setUpAtOfCopy(), folder, TF_VERSION_NAME);
            if (!w.ok)
            {
                c.status = Status::Failed;
                c.error = w.error;
                return;
            }
            c.latest = w.latest;
            c.latestName = isVersionName(w.latestName) ? w.latestName : std::string();
            if (w.upToDate)
            {
                c.status = Status::UpToDate;
                return;
            }
            c.status = Status::Available;
            c.count = w.count;
            addChanges(c, w.changes);
        }

        // TF_UPDATE_WEB=1: the check over HTTPS even where git is there (tests).
        bool forceWeb()
        {
            const char *e = std::getenv("TF_UPDATE_WEB");
            return e && *e == '1';
        }

        Check runCheck()
        {
            Check c;
            c.at = std::time(nullptr);
            if (!installed() || repoRoot().empty())
            {
                c.status = Status::NotInstalled;
                return c;
            }
            if (forceWeb())
            {
                runWebCheck(c);
                return c;
            }
            Ran r = git("rev-parse --abbrev-ref HEAD");
            if (!r.started)
            {
                runWebCheck(c);
                return c;
            }
            c.branch = trimmed(r.out);
            if (r.code != 0 || c.branch.empty() || c.branch == "HEAD")
                c.branch = "main";
            r = git("fetch --quiet --no-tags origin " + c.branch, std::chrono::seconds(120));
            if (r.timedOut || r.code != 0)
            {
                c.status = Status::Failed;
                const std::string line = lastLine(r.out);
                if (r.timedOut)
                    c.error = "no answer from the repository (network?)";
                else if (line.find("could not read Username") != std::string::npos || line.find("Authentication") != std::string::npos ||
                         line.find("terminal prompts disabled") != std::string::npos)
#if defined(_WIN32)
                    c.error = "the repository asked for a sign-in: run update.ps1 once in the install folder (it asks), then check again";
#else
                    c.error = "the repository asked for a sign-in: run update.sh once in the install folder, then check again";
#endif
                else
                    c.error = line.empty() ? "git fetch failed" : line;
                return c;
            }
            r = git("rev-parse --verify origin/" + c.branch);
            c.latest = trimmed(r.out);
            if (r.code != 0 || c.latest.empty())
            {
                c.status = Status::Failed;
                c.error = "the repository has no branch " + c.branch;
                return c;
            }
            c.latestName = versionAt(c.latest);
            std::string built = TF_VERSION_COMMIT;
            bool known = !built.empty() && git("cat-file -e " + built + "^{commit}").code == 0;
            // An update that needed no build (documentation only) leaves the exe at an older commit:
            // the copy is up to date as of the commit update.ps1 / setup.ps1 recorded (.setup.json's
            // SetUpAt), when that one comes after the build's.
            {
                const std::string setUpAt = setUpAtOfCopy();
                if (known && !setUpAt.empty() && setUpAt != built && git("merge-base --is-ancestor " + built + " " + setUpAt).code == 0)
                    built = setUpAt;
            }
            // (a build of origin's commit or of one after it - local commits - has nothing to get)
            if (built == c.latest || (known && git("merge-base --is-ancestor " + c.latest + " " + built).code == 0))
            {
                c.status = Status::UpToDate;
                return c;
            }
            c.status = Status::Available;
            const std::string range = known ? built + ".." + c.latest : c.latest;
            r = git("rev-list --count " + range);
            c.count = known ? std::max(1, std::atoi(r.out.c_str())) : 0;
            r = git("log --no-merges -n 40 --format=%h%x09%s " + range);
            std::istringstream text(r.out);
            std::vector<std::string> lines;
            for (std::string line; std::getline(text, line);)
                lines.push_back(line);
            addChanges(c, lines);
#if defined(_WIN32)
            // (TODO 425) How much of the game the update rebuilds here, said before it starts (tools\update_forecast.ps1:
            // from git and the record of earlier builds; an install from before the tool says nothing)
            const fs::path forecast = portRoot() / "tools" / "update_forecast.ps1";
            std::error_code ec;
            if (known && fs::exists(forecast, ec))
            {
                const Ran f = runHidden(L"powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File " + quoted(forecast) +
                                            L" -From " + widen(built) + L" -To " + widen(c.latest) + L" -Port " + quoted(portRoot()) + L" -Repo " +
                                            quoted(repoRoot()) + L" -Text",
                                        currentEnvironment(), std::chrono::seconds(60));
                std::istringstream said(f.out);
                for (std::string l; f.code == 0 && std::getline(said, l);)
                    if (trimmed(l).rfind("This update ", 0) == 0)
                    {
                        c.forecast = trimmed(l);
                        break;
                    }
            }
#endif
            return c;
        }

        void checkerLoop()
        {
            const char *firstEnv = std::getenv("TF_UPDATE_CHECK_AT");
            auto next = Clock::now() + std::chrono::seconds(firstEnv && *firstEnv ? std::atoi(firstEnv) : 20);
            for (;;)
            {
                bool asked = false;
                {
                    std::unique_lock lock(g_checkLock);
                    g_wake.wait_until(lock, next, [] { return g_checkNow.load(); });
                    asked = g_checkNow.exchange(false);
                    if (!asked)
                    {
                        if (Clock::now() < next)
                            continue;
                        next = Clock::now() + std::chrono::hours(4); // (the automatic check's time)
                        if (!g_auto.load())
                            continue;
                    }
                    g_check.status = Status::Checking;
                }
                Check result = runCheck();
                std::string what = result.status == Status::UpToDate       ? "up to date"
                                   : result.status == Status::Available    ? "a new version is there, " + displayName(result.latestName, result.latest) + " (" +
                                                                              shortHash(result.latest) + ", " + std::to_string(result.count) + " commits)"
                                   : result.status == Status::NotInstalled ? "not an installed copy (no check)"
                                                                           : "could not check: " + result.error;
                std::fprintf(stderr, "[updates] %s%s: %s\n", asked ? "checked (asked)" : "checked",
                             result.web ? " over the web (no Git here)" : "", what.c_str());
                {
                    std::lock_guard lock(g_checkLock);
                    g_check = std::move(result);
                }
                next = Clock::now() + std::chrono::hours(4);
            }
        }

        void startChecker()
        {
            static std::once_flag once;
            std::call_once(once, []
                           { std::thread(checkerLoop).detach(); });
        }

        Check checkNowState()
        {
            std::lock_guard lock(g_checkLock);
            return g_check;
        }

        // ---------------------------------------------------------------------------------
        // The resume marker: a few "key": "value" pairs.

        struct Marker
        {
            std::string commit; // the build that made the state
            std::string layout; // its guest_code::layoutKey
            std::string made;
        };

        bool writeMarker(const fs::path &path, const Marker &m)
        {
            std::ofstream out(path, std::ios::trunc);
            out << "{\n  \"version\": \"1\",\n  \"state\": \"" << resumeState().filename().string() << "\",\n  \"commit\": \"" << m.commit
                << "\",\n  \"layout\": \"" << m.layout << "\",\n  \"made\": \"" << m.made << "\"\n}\n";
            return static_cast<bool>(out);
        }

        bool readMarker(const fs::path &path, Marker &m)
        {
            std::ifstream in(path);
            if (!in)
                return false;
            std::stringstream text;
            text << in.rdbuf();
            if (field(text.str(), "version") != "1")
                return false;
            m.commit = field(text.str(), "commit");
            m.layout = field(text.str(), "layout");
            m.made = field(text.str(), "made");
            return true;
        }

        // ---------------------------------------------------------------------------------
        // The update's steps and the start's messages (the window thread, but for the message).

        enum class Phase
        {
            None,
            Saving,   // the moment being saved
            Quitting, // the updater started: the game closes
            Failed,
        };
        Phase g_phase = Phase::None;
        bool g_phaseResume = true;
        uint64_t g_savedBefore = 0u, g_failedBefore = 0u;
        Clock::time_point g_savingSince;
        std::string g_phaseMessage;
        // (TODO 451) The updater runs without a window of its own (no tfa-setup.exe beside the install, or
        // TF_UPDATE_HIDDEN): About says it is updating in the background, and where its log is.
        bool g_updaterHidden = false;
        std::string g_updateLog;
        // (TODO 426) "Start the game when the update is done" as the About shows it (states/update_options.json)
        bool g_startGame = true, g_startGameLoaded = false;
        std::string g_startGameNote;
        std::atomic<int> g_request{0}; // 1: update and resume, 2: update without resuming

        std::mutex g_messageLock;
        std::string g_startMessage;
        bool g_resumeRequested = false;

        void setStartMessage(const std::string &m)
        {
            std::lock_guard lock(g_messageLock);
            g_startMessage = m;
            std::fprintf(stderr, "[updates] %s\n", m.c_str());
        }

        std::string nowText()
        {
            const std::time_t t = std::time(nullptr);
            std::tm tm{};
#if defined(_WIN32)
            localtime_s(&tm, &t);
#else
            localtime_r(&t, &tm);
#endif
            char text[32];
            std::strftime(text, sizeof(text), "%Y-%m-%d %H:%M:%S", &tm);
            return text;
        }

        // (TODO 451) Where the update writes its log (update.ps1 / update.sh: the install's logs\ in the new layout, else
        // update.log in the copy).
        fs::path updateLogPath(const fs::path &repo)
        {
            std::error_code ec;
            if (install_layout::isNew() && fs::is_directory(install_layout::root() / "logs", ec))
                return install_layout::root() / "logs" / "update.log";
            return repo / "update.log";
        }
        // Under Proton / Wine the game cannot update itself: the update rebuilds the game, which needs
        // Visual Studio's build tools, and the updater is a Windows program or a PowerShell script.
        bool canUpdateHere() { return !update_web::runningUnderWine(); }

        // The updater waits for this process to end and starts the game again afterwards.
        bool launchUpdater(std::string &error)
        {
            const fs::path repo = repoRoot();
            if (repo.empty())
            {
                error = "this is not an installed copy of the game (no repository to update)";
                return false;
            }
            if (!canUpdateHere())
            {
                error = "the game runs under Proton / Wine here, where it cannot rebuild itself";
                return false;
            }
#if defined(_WIN32)
            const DWORD pid = GetCurrentProcessId();
            const bool hidden = [] { const char *e = std::getenv("TF_UPDATE_HIDDEN"); return e && *e == '1'; }();
            std::error_code ec;
            const fs::path setup = repo.parent_path() / "tfa-setup.exe";
            const bool withSetup = !hidden && fs::exists(setup, ec);
            std::wstring command;
            std::vector<std::wstring> env = childEnvironment();
            if (withSetup)
                // (TODO 451) The setup program's small updater window (the F1 menu's look: the versions, the patch notes, the
                // progress, a failure and its report); a setup from before it ignores --compact and shows its full window.
                command = quoted(setup) + L" --folder " + quoted(repo.parent_path()) + L" --update --compact --play --wait-pid " + std::to_wstring(pid);
            else
            {
                // (RemoteSigned: the copy's own scripts came with git, so they carry no Mark of the Web and run)
                // (TODO 451) No tfa-setup.exe: update.ps1 runs hidden too (never a command window), its output in update.log.
                command = L"powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File " + quoted(repo / "update.ps1") +
                          L" -WaitForPid " + std::to_wstring(pid) + L" -Play -StashLocalChanges";
                setVariable(env, L"TFA_UPDATE_NO_PAUSE", L"1"); // (no 30 s pause after a failure: nobody sees the window)
            }
            std::vector<wchar_t> line(command.begin(), command.end());
            line.push_back(L'\0');
            std::wstring block = environmentBlock(env);
            STARTUPINFOW si{};
            si.cb = sizeof(si);
            PROCESS_INFORMATION pi{};
            // (CREATE_NO_WINDOW for both: the setup is a windows program, update.ps1 gets a console nobody sees)
            const DWORD flags = CREATE_UNICODE_ENVIRONMENT | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW;
            // (out of the game's job, when it is in one that allows it: the updater outlives the game)
            BOOL ok = CreateProcessW(nullptr, line.data(), nullptr, nullptr, FALSE, flags | CREATE_BREAKAWAY_FROM_JOB, block.data(),
                                     repo.wstring().c_str(), &si, &pi);
            if (!ok)
                ok = CreateProcessW(nullptr, line.data(), nullptr, nullptr, FALSE, flags, block.data(), repo.wstring().c_str(), &si, &pi);
            if (!ok)
            {
                error = "Windows did not start the updater (error " + std::to_string(GetLastError()) + ")";
                return false;
            }
            CloseHandle(pi.hThread);
            CloseHandle(pi.hProcess);
            g_updaterHidden = !withSetup;
            g_updateLog = updateLogPath(repo).string();
            std::fprintf(stderr, "[updates] the updater started: %ls\n", command.c_str());
            return true;
#else
            const fs::path port = portRoot();
            const fs::path updater = port / "update.sh";
            if (access(updater.c_str(), R_OK) != 0)
            {
                error = "cannot read " + updater.string() + ": " + std::strerror(errno);
                return false;
            }
            // (TODO 451) The setup program's small updater window when it is beside the install and a desktop can show it
            // (not in the Steam Deck's Game Mode, where update.sh runs on its own as before).
            const bool hidden = [] { const char *e = std::getenv("TF_UPDATE_HIDDEN"); return e && *e == '1'; }();
            const auto set = [](const char *name) { const char *e = std::getenv(name); return e && *e; };
            const fs::path setup = repo.parent_path() / "tfa-setup";
            const bool withSetup = !hidden && access(setup.c_str(), X_OK) == 0 && (set("DISPLAY") || set("WAYLAND_DISPLAY")) &&
                                   !set("GAMESCOPE_WAYLAND_DISPLAY") && !set("SteamGamepadUI");
            const std::vector<std::string> command =
                withSetup ? std::vector<std::string>{setup.string(), "--folder", repo.parent_path().string(), "--update", "--compact", "--play",
                                                     "--wait-pid", std::to_string(getpid())}
                          : std::vector<std::string>{"bash", updater.string(), "--wait-pid", std::to_string(getpid()), "--play"};
            const std::vector<std::string> environment = childEnvironment();
            std::vector<char *> argv = pointers(command), env = pointers(environment);
            posix_spawn_file_actions_t actions;
            int status = posix_spawn_file_actions_init(&actions);
            if (status != 0)
            {
                error = "could not start the updater: " + std::string(std::strerror(status));
                return false;
            }
            status = posix_spawn_file_actions_addchdir_np(&actions, port.c_str());
            if (!status) status = posix_spawn_file_actions_addopen(&actions, STDIN_FILENO, "/dev/null", O_RDONLY, 0);
            // (update.sh writes update.log itself)
            if (!status) status = posix_spawn_file_actions_addopen(&actions, STDOUT_FILENO, "/dev/null", O_WRONLY, 0);
            if (!status) status = posix_spawn_file_actions_adddup2(&actions, STDOUT_FILENO, STDERR_FILENO);
            posix_spawnattr_t attr;
            bool haveAttr = false;
            if (!status)
            {
                status = posix_spawnattr_init(&attr);
                haveAttr = status == 0;
            }
            if (!status) status = posix_spawnattr_setflags(&attr, POSIX_SPAWN_SETSID);
            pid_t pid = 0;
            if (!status)
                status = posix_spawnp(&pid, argv[0], &actions, &attr, argv.data(), env.data());
            if (haveAttr)
                posix_spawnattr_destroy(&attr);
            posix_spawn_file_actions_destroy(&actions);
            if (status != 0)
            {
                error = "could not start the updater: " + std::string(std::strerror(status));
                return false;
            }
            g_updaterHidden = !withSetup;
            g_updateLog = updateLogPath(repo).string();
            std::fprintf(stderr, "[updates] the updater started: %s (%s)\n", command[0].c_str(), withSetup ? "its window" : "in the background");
            return true;
#endif
        }

        void clearResumeFiles()
        {
            removeQuietly(resumeMarker());
            removeQuietly(resumeAttempt());
            removeQuietly(resumeState());
        }
    }

    // ---------------------------------------------------------------------------------------------

    void noteLaunchEnvironment()
    {
        g_launchEnvironment = currentEnvironment();
    }

    void addSettings()
    {
        std::fprintf(stderr, "[updates] this version: %s\n", versionText().c_str());
        ps2_settings::Setting s;
        s.key = "TF_UPDATE_CHECK";
        s.section = "Updates"; // (the About page: mod_menu.cpp)
        s.label = "Check for updates automatically";
        s.help = "At start and every few hours, the game asks the repository whether a newer version is there (in the "
                 "background, never while you wait). A small notice says so; About shows what changed and updates.";
        s.choices = {{"1", "On"}, {"0", "Off"}};
        s.defaultValue = "1";
        s.apply = [](const std::string &value)
        {
            g_auto.store(value != "0");
            if (value != "0")
                g_wake.notify_all();
            return true;
        };
        ps2_settings::add(s);
        g_auto.store(ps2_settings::value("TF_UPDATE_CHECK") != "0");
        startChecker();
    }

    void beginResume(PS2Runtime &runtime)
    {
        std::error_code ec;
        std::string message;
        // What update.ps1 left: "ok <commit>" or "failed <why>".
        if (std::ifstream in(updateResult()); in)
        {
            std::string word, rest;
            in >> word;
            std::getline(in, rest);
            rest = trimmed(rest);
            if (word == "ok")
            {
                // (the number of the commit updated to; this build's own when it is that commit)
                std::string name = versionAt(rest);
                if (name.empty() && !rest.empty() && std::string(TF_VERSION_COMMIT).rfind(rest, 0) == 0)
                    name = TF_VERSION_NAME;
                message = "Updated to version " + displayName(name, rest) + ".";
            }
            else if (word == "failed")
                message = "The update did not finish: " + rest + " (update.log in the install folder). This is the version you had.";
            in.close();
            removeQuietly(updateResult());
        }
        if (std::ifstream in(updateKept()); in)
        {
            std::string branch;
            std::getline(in, branch);
            branch = trimmed(branch);
            in.close();
            removeQuietly(updateKept());
            if (!branch.empty())
                message += (message.empty() ? "" : " ") + std::string("Your own changes were kept on the branch ") + branch + "; nothing was lost.";
        }
        if (const char *failed = std::getenv("TF_RESUME_FAILED"); failed && *failed == '1')
        {
            message += (message.empty() ? "" : " ") +
                       std::string("The game could not go on from where you were (the new version cannot read that moment), so it "
                                   "started normally: your memory card saves are all there.");
        }
        else if (fs::exists(resumeAttempt(), ec))
        {
            // (a start that was to resume ended before it could: not tried again)
            message += (message.empty() ? "" : " ") +
                       std::string("The last start could not go on from where you were; this one starts normally: your memory "
                                   "card saves are all there.");
            clearResumeFiles();
        }
        Marker m;
        if (fs::exists(resumeMarker(), ec))
        {
            const bool off = [] { const char *e = std::getenv("TF_RESUME"); return e && *e == '0'; }();
            const std::string layout = hex64(guest_code::layoutKey());
            if (off)
                std::fprintf(stderr, "[updates] TF_RESUME=0: the resume left by the update is not loaded\n");
            else if (!readMarker(resumeMarker(), m) || !fs::exists(resumeState(), ec))
            {
                message += (message.empty() ? "" : " ") + std::string("The moment saved before the update is missing: the game starts normally.");
                clearResumeFiles();
            }
            else if (m.layout != layout)
            {
                std::fprintf(stderr, "[updates] the saved moment's added-code layout %s is not this build's %s\n", m.layout.c_str(),
                             layout.c_str());
                message += (message.empty() ? "" : " ") +
                           std::string("This version changed how the game's mods hook in, so it cannot go on from where you were: it "
                                       "starts normally (your memory card saves are all there).");
                clearResumeFiles();
            }
            else
            {
                fs::rename(resumeMarker(), resumeAttempt(), ec);
                if (ec)
                    removeQuietly(resumeMarker());
                runtime.eeScheduler().requestLoadState(resumeState());
                g_resumeRequested = true;
                std::fprintf(stderr, "[updates] resuming from %s (made %s by build %s)\n", resumeState().string().c_str(), m.made.c_str(),
                             shortHash(m.commit).c_str());
            }
        }
        if (!message.empty())
            setStartMessage(message);
    }

    bool afterRun(PS2Runtime &runtime)
    {
        std::error_code ec;
        if (!g_resumeRequested || runtime.eeScheduler().loadedStateCount() != 0u || !fs::exists(resumeAttempt(), ec))
            return false;
        // The runtime stopped at the load (it says why in the log): the game once more, normally.
        clearResumeFiles();
#if defined(_WIN32)
        std::vector<std::wstring> env = childEnvironment();
        setVariable(env, L"TF_RESUME_FAILED", L"1");
        std::wstring block = environmentBlock(env);
        const std::wstring commandLine = GetCommandLineW();
        std::vector<wchar_t> command(commandLine.begin(), commandLine.end());
        command.push_back(L'\0');
        STARTUPINFOEXW startup{};
        startup.StartupInfo.cb = sizeof(startup);
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
        startup.StartupInfo.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
        startup.StartupInfo.hStdError = GetStdHandle(STD_ERROR_HANDLE);
        // (TODO 414) Only the three standard handles go to the game started again, as in the restart (ps2_settings.cpp
        // startAgain, patch 0205): every inheritable handle would hand it this one's open disc files for its whole life.
        std::vector<HANDLE> inherit;
        for (HANDLE h : {startup.StartupInfo.hStdInput, startup.StartupInfo.hStdOutput, startup.StartupInfo.hStdError})
        {
            DWORD flags = 0;
            if (h && h != INVALID_HANDLE_VALUE && GetHandleInformation(h, &flags) && (flags & HANDLE_FLAG_INHERIT) &&
                std::find(inherit.begin(), inherit.end(), h) == inherit.end())
                inherit.push_back(h);
        }
        std::vector<unsigned char> attributes;
        bool withList = false;
        if (!inherit.empty())
        {
            SIZE_T size = 0;
            InitializeProcThreadAttributeList(nullptr, 1, 0, &size);
            attributes.resize(size);
            auto *list = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(attributes.data());
            if (size && InitializeProcThreadAttributeList(list, 1, 0, &size))
            {
                if (UpdateProcThreadAttribute(list, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, inherit.data(), inherit.size() * sizeof(HANDLE),
                                              nullptr, nullptr))
                {
                    startup.lpAttributeList = list;
                    withList = true;
                }
                else
                    DeleteProcThreadAttributeList(list);
            }
        }
        PROCESS_INFORMATION process{};
        std::fprintf(stderr, "[updates] the saved moment did not load: the game starts again, normally\n");
        std::fflush(stdout);
        std::fflush(stderr);
        const BOOL started = CreateProcessW(nullptr, command.data(), nullptr, nullptr, inherit.empty() ? FALSE : TRUE,
                                            CREATE_UNICODE_ENVIRONMENT | (withList ? EXTENDED_STARTUPINFO_PRESENT : 0u), block.data(),
                                            nullptr, &startup.StartupInfo, &process);
        if (withList)
            DeleteProcThreadAttributeList(startup.lpAttributeList);
        if (!started)
            return false;
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
        return true;
#else
        std::ifstream commandLine("/proc/self/cmdline", std::ios::binary);
        std::vector<std::string> command;
        for (std::string arg; std::getline(commandLine, arg, '\0');)
            command.push_back(std::move(arg));
        if (commandLine.bad() || command.empty())
        {
            std::fprintf(stderr, "[updates] cannot read the game's original command line\n");
            return false;
        }
        std::vector<std::string> environment = childEnvironment();
        setVariable(environment, "TF_RESUME_FAILED", "1");
        std::vector<char *> argv = pointers(command), env = pointers(environment);
        std::fprintf(stderr, "[updates] the saved moment did not load: the game starts again, normally\n");
        std::fflush(stdout);
        std::fflush(stderr);
        execve("/proc/self/exe", argv.data(), env.data());
        std::fprintf(stderr, "[updates] could not restart the game: %s\n", std::strerror(errno));
        return false;
#endif
    }

    void frame(PS2Runtime &runtime)
    {
        EeScheduler &ee = runtime.eeScheduler();
        if (g_resumeRequested && ee.loadedStateCount() != 0u)
        {
            g_resumeRequested = false;
            clearResumeFiles();
            std::string message;
            {
                std::lock_guard lock(g_messageLock);
                message = g_startMessage;
            }
            setStartMessage((message.empty() ? "" : message + " ") + "You are back where you were.");
        }

        // TF_UPDATE_TEST=<vblank> (tests): "Update now" at that tick.
        static const uint64_t testAt = std::getenv("TF_UPDATE_TEST") ? std::strtoull(std::getenv("TF_UPDATE_TEST"), nullptr, 10) : 0u;
        static bool tested = false;
        if (testAt != 0u && !tested && ee.currentVSyncTick() >= testAt)
        {
            tested = true;
            std::fprintf(stderr, "[updates] TF_UPDATE_TEST: update now (vblank %llu)\n", static_cast<unsigned long long>(ee.currentVSyncTick()));
            g_request.store(1);
        }

        if (const int request = g_request.exchange(0); request != 0 && g_phase != Phase::Saving && g_phase != Phase::Quitting)
        {
            g_phaseMessage.clear();
            g_phaseResume = request == 1;
            clearResumeFiles();
            if (g_phaseResume)
            {
                std::error_code ec;
                fs::create_directories(statesDir(), ec);
                g_savedBefore = ee.savedStateCount();
                g_failedBefore = ee.failedStateSaveCount();
                g_savingSince = Clock::now();
                g_phase = Phase::Saving;
                ee.requestSaveState(resumeState());
                std::fprintf(stderr, "[updates] saving the moment before updating: %s\n", resumeState().string().c_str());
            }
            else
            {
                std::string error;
                if (launchUpdater(error))
                {
                    g_phase = Phase::Quitting;
                    runtime.requestStop();
                }
                else
                {
                    g_phase = Phase::Failed;
                    g_phaseMessage = "Could not update: " + error + ".";
                }
            }
        }

        if (g_phase == Phase::Saving)
        {
            if (ee.savedStateCount() != g_savedBefore)
            {
                Marker m{TF_VERSION_COMMIT, hex64(guest_code::layoutKey()), nowText()};
                std::string error;
                if (!writeMarker(resumeMarker(), m))
                    error = "cannot write " + resumeMarker().string();
                else if (launchUpdater(error))
                {
                    g_phase = Phase::Quitting;
                    std::fprintf(stderr, "[updates] the moment is saved: the game closes for the update\n");
                    runtime.requestStop();
                    return;
                }
                clearResumeFiles();
                g_phase = Phase::Failed;
                g_phaseMessage = "Could not update: " + error + ".";
            }
            else if (ee.failedStateSaveCount() != g_failedBefore || Clock::now() - g_savingSince > std::chrono::seconds(20))
            {
                clearResumeFiles();
                g_phase = Phase::Failed;
                g_phaseMessage = "The game cannot be saved at this moment (a movie or a loading screen): try again in a moment, or "
                                 "update without coming back here (you go on from your memory card save).";
            }
        }
    }

    bool updateAvailable()
    {
        return checkNowState().status == Status::Available;
    }

    std::string noticeText()
    {
        const Check c = checkNowState();
        if (c.status != Status::Available)
            return {};
        const std::string name = c.latestName.empty() ? std::string() : ": v" + c.latestName;
        return c.count > 0 ? "Update available" + name + " (" + std::to_string(c.count) + (c.count == 1 ? " change" : " changes") + ") - F1, About"
                           : "Update available" + name + " - F1, About";
    }

    std::string startMessage()
    {
        std::lock_guard lock(g_messageLock);
        return g_startMessage;
    }

    std::string versionText()
    {
        const std::string commit = TF_VERSION_COMMIT;
        const std::string name = TF_VERSION_NAME;
        const bool dev = !installed();
        if (commit.empty() && name.empty())
            return "unknown (built without git)";
        // "v0.1.3 (2026-11-01)"; a development build "v0.1.3 development build (2026-11-01, 1a2b3c4)";
        // before the VERSION file (TODO 111) the commit's code as before: "1a2b3c4 (2026-10-31)".
        std::string text = name.empty() ? shortHash(commit) : "v" + name + (dev ? " development build" : "");
        std::string details = TF_VERSION_DATE;
        if (!name.empty() && dev && !commit.empty())
            details += (details.empty() ? "" : ", ") + shortHash(commit);
        if (!details.empty())
            text += " (" + details + ")";
        if (TF_VERSION_LOCAL)
            text += " + changes of its own";
        return text;
    }

    std::string buildLine()
    {
        return std::string(*TF_VERSION_NAME ? TF_VERSION_NAME : "?") + ", commit " + TF_VERSION_COMMIT + ", branch " + TF_VERSION_BRANCH + ", " +
               TF_VERSION_DATE + " (" + TF_VERSION_KIND + (TF_VERSION_LOCAL ? ", with local changes" : "") + ")";
    }

    void drawAbout(PS2Runtime &runtime, const std::function<void()> &settings)
    {
#if defined(PS2X_ENABLE_DEBUG_UI)
        (void)runtime;
        menu_style::heading("This version");
        ImGui::TextUnformatted(("Transformers PC version " + versionText()).c_str());
        if (installed() && !repoRoot().empty())
            ImGui::TextDisabled("Branch %s, commit %s, installed in %s", *TF_VERSION_BRANCH ? TF_VERSION_BRANCH : "?",
                                *TF_VERSION_COMMIT ? shortHash(TF_VERSION_COMMIT).c_str() : "?", repoRoot().string().c_str());
        else
            ImGui::TextDisabled("A development build (%s%s): it is not updated from here, git is.", *TF_VERSION_BRANCH ? "branch " : "",
                                TF_VERSION_BRANCH);
        if (const std::string m = startMessage(); !m.empty())
            ImGui::TextWrapped("%s", m.c_str());

        menu_style::heading("Updates");
        if (!installed() || repoRoot().empty())
        {
#if defined(_WIN32)
            ImGui::TextDisabled("Updates come with an install made by tfa-setup.exe or setup.ps1.");
#else
            ImGui::TextDisabled("Updates need a git checkout with update.sh.");
#endif
            return;
        }
        if (settings)
            settings(); // (Check for updates automatically)
        const Check c = checkNowState();
        char when[32] = "";
        if (c.at != 0)
        {
            std::tm tm{};
#if defined(_WIN32)
            localtime_s(&tm, &c.at);
#else
            localtime_r(&c.at, &tm);
#endif
            std::strftime(when, sizeof(when), "%H:%M", &tm);
        }
        switch (c.status)
        {
        case Status::NotChecked:
            ImGui::TextDisabled("Not checked yet.");
            break;
        case Status::Checking:
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("amber")), "Checking...");
            break;
        case Status::UpToDate:
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("blue")), "Up to date (checked at %s).", when);
            break;
        case Status::Available:
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("amber")), "A new version is available: %s%s (checked at %s).",
                               displayName(c.latestName, c.latest).c_str(),
                               c.count > 0 ? (", " + std::to_string(c.count) + (c.count == 1 ? " change" : " changes")).c_str() : "", when);
            if (!c.latestName.empty())
                ImGui::TextDisabled("(commit %s)", shortHash(c.latest).c_str());
            if (!c.forecast.empty()) // (TODO 425: an update that rebuilds most of the game says so before it starts)
                ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour(c.forecast.find(" most of the game") != std::string::npos ? "amber" : "blue")),
                                   "%s", c.forecast.c_str());
            break;
        case Status::Failed:
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("red")), "Could not check (at %s): %s", when, c.error.c_str());
            break;
        case Status::NotInstalled:
            break;
        }
        ImGui::Dummy(ImVec2(0.0f, 4.0f));
        if (!g_startGameLoaded) // (TODO 426: read once, written by the checkbox below)
        {
            g_startGame = readStartGameAfterUpdate();
            g_startGameLoaded = true;
        }
        const bool busy = c.status == Status::Checking || g_phase == Phase::Saving || g_phase == Phase::Quitting;
        ImGui::BeginDisabled(busy);
        if (menu_style::button("Check now"))
        {
            g_checkNow.store(true);
            g_wake.notify_all();
        }
        if (c.status == Status::Available && canUpdateHere())
        {
            ImGui::SameLine();
            if (menu_style::button("Update now", true))
                g_request.store(1);
            if (ImGui::IsItemHovered())
                menu_style::setHelp(g_startGame ? "The game saves this moment, closes, updates (it is rebuilt on this PC: a few minutes) and starts "
                                                  "again right here. Your mods, their choices and your settings stay as they are."
                                                : "The game saves this moment, closes and updates (it is rebuilt on this PC: a few minutes). It is "
                                                  "not started afterwards (the choice below). Your mods, their choices and your settings stay as they are.");
            if (g_phase == Phase::Failed && g_phaseResume)
            {
                ImGui::SameLine();
                if (menu_style::button("Update without coming back here"))
                    g_request.store(2);
            }
        }
        ImGui::EndDisabled();
        // (TODO 426) Whether the game starts again when the update is done (an update left overnight: unticked, it ends on
        // "Update done"). Saved at once; the setup's update window shows the same choice.
        if (ImGui::Checkbox("Start the game when the update is done", &g_startGame))
            g_startGameNote = writeStartGameAfterUpdate(g_startGame);
        if (ImGui::IsItemHovered())
            menu_style::setHelp("Untick it to leave an update running (overnight, say) without the game starting again at its end. "
                                "Remembered for the next updates; the setup's update window shows the same choice.");
        if (!g_startGameNote.empty())
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("red")), "%s", g_startGameNote.c_str());
        if (c.web && (c.status == Status::UpToDate || c.status == Status::Available))
            ImGui::TextDisabled("Checked with GitHub over the web: Git cannot be started here.");
        if (c.status == Status::Available && !canUpdateHere())
            ImGui::TextWrapped("The game runs under Proton here (a Steam Deck or another Linux PC), where it cannot rebuild itself. "
                               "Update it on a Windows PC (tfa-setup.exe, or update.ps1 in its folder) and copy the folder over, "
                               "or use a Linux build of the game.");
        if (g_phase == Phase::Saving)
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("amber")), "Saving this moment...");
        else if (g_phase == Phase::Quitting && g_updaterHidden)
        {
            // (TODO 451) no updater window: said here, with the log to look at
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("amber")), "%s",
                               g_startGame ? "Updating in the background; the game starts again when it is done."
                                           : "Updating in the background; the game stays closed afterwards (the choice below).");
            ImGui::TextDisabled("The update's log: %s", g_updateLog.c_str());
        }
        else if (g_phase == Phase::Quitting)
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("amber")), "The game closes for the update and comes back by itself.");
        else if (g_phase == Phase::Failed)
            ImGui::TextColored(ImGui::ColorConvertU32ToFloat4(menu_style::colour("red")), "%s", g_phaseMessage.c_str());
        if (c.status == Status::Available && !c.changes.empty())
        {
            menu_style::heading("What is new");
            for (const std::string &line : c.changes)
                ImGui::TextWrapped("%s", line.c_str());
            if (c.count > static_cast<int>(c.changes.size()))
                ImGui::TextDisabled("(and more: %d commits in all)", c.count);
        }
        ImGui::Dummy(ImVec2(0.0f, 4.0f));
        ImGui::TextDisabled("Updating builds the new version on this PC (a few minutes to a quarter of an hour, more when the "
                            "recompiler changed). Mods\\, the mods' on / off choices and settings.ini are kept.");
#else
        (void)runtime;
        (void)settings;
#endif
    }
}
