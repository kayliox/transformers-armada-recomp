// The update check without git: update_web.h has the long form.

#include "update_web.h"

#include <algorithm>
#include <cstdlib>
#include <fstream>
#include <map>
#include <memory>
#include <sstream>

#if defined(_WIN32)
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <winhttp.h>
#pragma comment(lib, "winhttp.lib")
#endif

namespace fs = std::filesystem;

namespace update_web
{
    namespace
    {
        std::string trimmed(std::string s)
        {
            const char *space = " \t\r\n";
            s.erase(0, s.find_first_not_of(space));
            const size_t end = s.find_last_not_of(space);
            s.erase(end == std::string::npos ? 0 : end + 1);
            return s;
        }

        std::string readFile(const fs::path &p)
        {
            std::ifstream in(p, std::ios::binary);
            std::stringstream text;
            text << in.rdbuf();
            return text.str();
        }

        // ---------------------------------------------------------------------------------
        // A small JSON reader: enough for GitHub's answers (objects, arrays, strings, numbers).

        struct Json
        {
            enum Type { Null, Bool, Number, String, Array, Object } type = Null;
            double number = 0.0;
            std::string text;
            std::vector<Json> items;
            // An object's members as two lists (key i belongs to value i): a std::pair<std::string, Json> here would
            // need Json complete, which clang with libstdc++ 15 refuses (vector itself may hold an incomplete type).
            std::vector<std::string> keys;
            std::vector<Json> values;

            const Json *get(const char *key) const
            {
                for (size_t n = 0; n < keys.size(); ++n)
                    if (keys[n] == key)
                        return &values[n];
                return nullptr;
            }
            std::string str(const char *key) const
            {
                const Json *v = get(key);
                return v && v->type == String ? v->text : std::string();
            }
            double num(const char *key) const
            {
                const Json *v = get(key);
                return v && v->type == Number ? v->number : 0.0;
            }
        };

        struct Parser
        {
            const std::string &s;
            size_t i = 0;
            int depth = 0;

            void space()
            {
                while (i < s.size() && (s[i] == ' ' || s[i] == '\t' || s[i] == '\r' || s[i] == '\n'))
                    ++i;
            }

            static void utf8(std::string &out, unsigned cp)
            {
                if (cp < 0x80)
                    out += static_cast<char>(cp);
                else if (cp < 0x800)
                {
                    out += static_cast<char>(0xC0 | (cp >> 6));
                    out += static_cast<char>(0x80 | (cp & 0x3F));
                }
                else if (cp < 0x10000)
                {
                    out += static_cast<char>(0xE0 | (cp >> 12));
                    out += static_cast<char>(0x80 | ((cp >> 6) & 0x3F));
                    out += static_cast<char>(0x80 | (cp & 0x3F));
                }
                else
                {
                    out += static_cast<char>(0xF0 | (cp >> 18));
                    out += static_cast<char>(0x80 | ((cp >> 12) & 0x3F));
                    out += static_cast<char>(0x80 | ((cp >> 6) & 0x3F));
                    out += static_cast<char>(0x80 | (cp & 0x3F));
                }
            }

            bool hex4(unsigned &v)
            {
                if (i + 4 > s.size())
                    return false;
                v = 0;
                for (int k = 0; k < 4; ++k)
                {
                    const char c = s[i++];
                    v <<= 4;
                    if (c >= '0' && c <= '9')
                        v |= static_cast<unsigned>(c - '0');
                    else if (c >= 'a' && c <= 'f')
                        v |= static_cast<unsigned>(c - 'a' + 10);
                    else if (c >= 'A' && c <= 'F')
                        v |= static_cast<unsigned>(c - 'A' + 10);
                    else
                        return false;
                }
                return true;
            }

            bool string(std::string &out)
            {
                if (i >= s.size() || s[i] != '"')
                    return false;
                ++i;
                while (i < s.size())
                {
                    const char c = s[i++];
                    if (c == '"')
                        return true;
                    if (c != '\\')
                    {
                        out += c;
                        continue;
                    }
                    if (i >= s.size())
                        return false;
                    switch (const char e = s[i++])
                    {
                    case '"': case '\\': case '/': out += e; break;
                    case 'b': out += '\b'; break;
                    case 'f': out += '\f'; break;
                    case 'n': out += '\n'; break;
                    case 'r': out += '\r'; break;
                    case 't': out += '\t'; break;
                    case 'u':
                    {
                        unsigned cp = 0;
                        if (!hex4(cp))
                            return false;
                        // (a surrogate pair: one character above U+FFFF)
                        if (cp >= 0xD800 && cp < 0xDC00 && i + 1 < s.size() && s[i] == '\\' && s[i + 1] == 'u')
                        {
                            i += 2;
                            unsigned low = 0;
                            if (!hex4(low))
                                return false;
                            if (low >= 0xDC00 && low < 0xE000)
                                cp = 0x10000 + ((cp - 0xD800) << 10) + (low - 0xDC00);
                        }
                        utf8(out, cp);
                        break;
                    }
                    default: return false;
                    }
                }
                return false;
            }

            bool value(Json &v)
            {
                if (++depth > 64)
                    return false;
                space();
                if (i >= s.size())
                    return false;
                bool ok = true;
                const char c = s[i];
                if (c == '{')
                {
                    v.type = Json::Object;
                    ++i;
                    space();
                    if (i < s.size() && s[i] == '}')
                        ++i;
                    else
                        for (;;)
                        {
                            space();
                            std::string key;
                            Json item;
                            if (!string(key))
                                return false;
                            space();
                            if (i >= s.size() || s[i++] != ':' || !value(item))
                                return false;
                            v.keys.push_back(std::move(key));
                            v.values.push_back(std::move(item));
                            space();
                            if (i < s.size() && s[i] == ',')
                            {
                                ++i;
                                continue;
                            }
                            if (i < s.size() && s[i] == '}')
                            {
                                ++i;
                                break;
                            }
                            return false;
                        }
                }
                else if (c == '[')
                {
                    v.type = Json::Array;
                    ++i;
                    space();
                    if (i < s.size() && s[i] == ']')
                        ++i;
                    else
                        for (;;)
                        {
                            Json item;
                            if (!value(item))
                                return false;
                            v.items.push_back(std::move(item));
                            space();
                            if (i < s.size() && s[i] == ',')
                            {
                                ++i;
                                continue;
                            }
                            if (i < s.size() && s[i] == ']')
                            {
                                ++i;
                                break;
                            }
                            return false;
                        }
                }
                else if (c == '"')
                {
                    v.type = Json::String;
                    ok = string(v.text);
                }
                else if (s.compare(i, 4, "true") == 0 || s.compare(i, 5, "false") == 0)
                {
                    v.type = Json::Bool;
                    v.number = s[i] == 't' ? 1.0 : 0.0;
                    i += s[i] == 't' ? 4 : 5;
                }
                else if (s.compare(i, 4, "null") == 0)
                    i += 4;
                else
                {
                    v.type = Json::Number;
                    char *end = nullptr;
                    v.number = std::strtod(s.c_str() + i, &end);
                    const size_t used = static_cast<size_t>(end - (s.c_str() + i));
                    ok = used > 0;
                    i += used;
                }
                --depth;
                return ok;
            }
        };

        bool parseJson(const std::string &text, Json &out)
        {
            Parser p{text};
            if (!p.value(out))
                return false;
            p.space();
            return p.i == text.size();
        }

        // ---------------------------------------------------------------------------------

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

        bool isSha(const std::string &s)
        {
            return s.size() == 40 && std::all_of(s.begin(), s.end(), [](char c) { return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f'); });
        }

        // A path segment as GitHub wants it in a URL (a branch "feature/x" keeps its slash in
        // /commits/<ref>, which GitHub reads as one name).
        std::string escaped(const std::string &s, bool keepSlash)
        {
            static const char *digits = "0123456789ABCDEF";
            std::string out;
            for (unsigned char c : s)
            {
                if ((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == '-' || c == '_' || c == '.' ||
                    c == '~' || (keepSlash && c == '/'))
                    out += static_cast<char>(c);
                else
                {
                    out += '%';
                    out += digits[c >> 4];
                    out += digits[c & 15];
                }
            }
            return out;
        }

        // Why GitHub said no, for the About page.
        std::string refusal(const Response &r, const std::string &what)
        {
            if (r.status == 0)
                return r.error.empty() ? "no answer from GitHub (network?)" : r.error;
            if (r.status == 403 || r.status == 429)
                return "GitHub refused for now (too many checks from this network in the last hour): try again later";
            if (r.status == 404)
                return what;
            return "GitHub answered " + std::to_string(r.status);
        }
    }

    bool parseGithubUrl(const std::string &urlIn, std::string &owner, std::string &name)
    {
        std::string url = trimmed(urlIn);
        std::string rest;
        for (const char *prefix : {"https://github.com/", "http://github.com/", "https://www.github.com/", "git@github.com:",
                                   "ssh://git@github.com/", "git://github.com/"})
        {
            if (url.rfind(prefix, 0) == 0)
            {
                rest = url.substr(std::char_traits<char>::length(prefix));
                break;
            }
        }
        // (https://user@github.com/... - a sign-in name in the address)
        if (rest.empty())
        {
            const size_t at = url.find("@github.com/");
            if (url.rfind("https://", 0) == 0 && at != std::string::npos && url.find('/', 8) > at)
                rest = url.substr(at + 12);
        }
        while (!rest.empty() && rest.back() == '/')
            rest.pop_back();
        if (rest.size() > 4 && rest.compare(rest.size() - 4, 4, ".git") == 0)
            rest.resize(rest.size() - 4);
        const size_t slash = rest.find('/');
        if (slash == std::string::npos || slash == 0 || slash + 1 >= rest.size() || rest.find('/', slash + 1) != std::string::npos)
            return false;
        owner = rest.substr(0, slash);
        name = rest.substr(slash + 1);
        return true;
    }

    bool readRepo(const fs::path &repoRoot, Repo &out, std::string &error)
    {
        std::error_code ec;
        fs::path gitDir = repoRoot / ".git";
        // (a .git file - a worktree or a submodule - says where the real folder is)
        if (fs::is_regular_file(gitDir, ec))
        {
            std::string line = trimmed(readFile(gitDir));
            if (line.rfind("gitdir:", 0) != 0)
            {
                error = "the copy's .git cannot be read";
                return false;
            }
            fs::path target = trimmed(line.substr(7));
            gitDir = target.is_absolute() ? target : repoRoot / target;
        }
        // HEAD: "ref: refs/heads/<branch>"
        const std::string head = trimmed(readFile(gitDir / "HEAD"));
        out.branch = head.rfind("ref: refs/heads/", 0) == 0 ? head.substr(16) : "main";
        // config of a worktree lives in the main .git (commondir)
        fs::path configDir = gitDir;
        if (const std::string common = trimmed(readFile(gitDir / "commondir")); !common.empty())
            configDir = fs::path(common).is_absolute() ? fs::path(common) : gitDir / common;
        std::istringstream config(readFile(configDir / "config"));
        std::string line, url;
        bool inOrigin = false;
        while (std::getline(config, line))
        {
            line = trimmed(line);
            if (!line.empty() && line[0] == '[')
            {
                inOrigin = line == "[remote \"origin\"]";
                continue;
            }
            if (!inOrigin)
                continue;
            const size_t eq = line.find('=');
            if (eq != std::string::npos && trimmed(line.substr(0, eq)) == "url")
            {
                url = trimmed(line.substr(eq + 1));
                break;
            }
        }
        if (url.empty())
        {
            error = "the copy has no origin to check";
            return false;
        }
        if (!parseGithubUrl(url, out.owner, out.name))
        {
            error = "without Git the game can only check a copy of a GitHub repository (origin is " + url + ")";
            return false;
        }
        return true;
    }

#if defined(_WIN32)
    Response httpsGet(const std::string &host, const std::string &path, const std::string &accept)
    {
        Response r;
        struct Handle
        {
            HINTERNET h = nullptr;
            ~Handle()
            {
                if (h)
                    WinHttpCloseHandle(h);
            }
        };
        Handle session, connection, request;
        session.h = WinHttpOpen(L"TransformersRecomp-update-check", WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_NO_PROXY_NAME,
                                WINHTTP_NO_PROXY_BYPASS, 0);
        if (!session.h)
        {
            r.error = "the web could not be used (WinHTTP error " + std::to_string(GetLastError()) + ")";
            return r;
        }
        WinHttpSetTimeouts(session.h, 15000, 15000, 15000, 30000);
        connection.h = WinHttpConnect(session.h, widen(host).c_str(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if (connection.h)
            request.h = WinHttpOpenRequest(connection.h, L"GET", widen(path).c_str(), nullptr, WINHTTP_NO_REFERER,
                                           WINHTTP_DEFAULT_ACCEPT_TYPES, WINHTTP_FLAG_SECURE);
        std::wstring headers = L"Accept: " + widen(accept) + L"\r\nX-GitHub-Api-Version: 2022-11-28\r\n";
        if (!request.h || !WinHttpSendRequest(request.h, headers.c_str(), static_cast<DWORD>(-1L), WINHTTP_NO_REQUEST_DATA, 0, 0, 0) ||
            !WinHttpReceiveResponse(request.h, nullptr))
        {
            const DWORD e = GetLastError();
            r.error = e == ERROR_WINHTTP_TIMEOUT                ? "no answer from GitHub (network?)"
                      : e == ERROR_WINHTTP_NAME_NOT_RESOLVED    ? "GitHub could not be found (no network?)"
                      : e == ERROR_WINHTTP_CANNOT_CONNECT       ? "GitHub could not be reached (no network?)"
                                                                : "the connection to GitHub failed (error " + std::to_string(e) + ")";
            return r;
        }
        DWORD status = 0, size = sizeof(status);
        WinHttpQueryHeaders(request.h, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_HEADER_NAME_BY_INDEX, &status, &size,
                            WINHTTP_NO_HEADER_INDEX);
        r.status = static_cast<int>(status);
        for (;;)
        {
            DWORD available = 0;
            if (!WinHttpQueryDataAvailable(request.h, &available) || available == 0)
                break;
            const size_t at = r.body.size();
            r.body.resize(at + available);
            DWORD got = 0;
            if (!WinHttpReadData(request.h, r.body.data() + at, available, &got))
            {
                r.body.resize(at);
                break;
            }
            r.body.resize(at + got);
            if (r.body.size() > (16u << 20)) // (GitHub's answers are far smaller)
                break;
        }
        return r;
    }
#else
    // (Linux / other builds: the native build runs the system's git, so this check over the web is only the
    // fallback for a PC without Git; there is no HTTPS client here yet)
    Response httpsGet(const std::string &, const std::string &, const std::string &)
    {
        Response r;
        r.error = "the check over the web is only in the Windows build (install Git to check for updates)";
        return r;
    }
#endif

    Result check(const Repo &repo, const std::string &built, const std::string &setUpAt, const std::string &versionFolder,
                 const std::string &ownName, const Fetch &fetch)
    {
        Result c;
        const std::string api = "api.github.com";
        const std::string base = "/repos/" + escaped(repo.owner, false) + "/" + escaped(repo.name, false);

        // 1. The branch's newest commit.
        Response r = fetch(api, base + "/commits/" + escaped(repo.branch, true), "application/vnd.github.sha");
        if (r.status != 200)
        {
            c.error = refusal(r, "GitHub has no branch " + repo.branch + " in " + repo.owner + "/" + repo.name);
            return c;
        }
        c.latest = trimmed(r.body);
        if (!isSha(c.latest))
        {
            c.error = "GitHub's answer could not be read";
            return c;
        }

        // 2. Its number (raw.githubusercontent.com: not counted in the API's hourly allowance).
        r = fetch("raw.githubusercontent.com", "/" + escaped(repo.owner, false) + "/" + escaped(repo.name, false) + "/" + c.latest + "/" +
                                                   versionFolder + "VERSION",
                  "text/plain");
        if (r.status == 200)
            c.latestName = trimmed(r.body);

        if (built == c.latest || (!setUpAt.empty() && setUpAt == c.latest))
        {
            c.ok = c.upToDate = true;
            return c;
        }

        // How a commit stands against another: "ahead" (head has commits base lacks), "behind",
        // "identical", "diverged"; 404 when GitHub does not know one of them.
        auto compare = [&](const std::string &from, const std::string &to, Json &out, Response &resp)
        {
            resp = fetch(api, base + "/compare/" + escaped(from, false) + "..." + escaped(to, false), "application/vnd.github+json");
            return resp.status == 200 && parseJson(resp.body, out) && out.type == Json::Object;
        };

        // (an update that needed no build leaves the exe at an older commit: the copy is up to date as
        // of SetUpAt, when that one comes after the build's - as the git check does)
        std::string from = built;
        Json cmp;
        if (!setUpAt.empty() && setUpAt != built && !built.empty())
        {
            Json step;
            Response sr;
            if (compare(built, setUpAt, step, sr))
            {
                const std::string s = step.str("status");
                if (s == "ahead" || s == "identical")
                    from = setUpAt;
            }
        }
        if (from.empty() || !compare(from, c.latest, cmp, r))
        {
            if (!from.empty() && r.status != 404)
            {
                c.error = r.status == 200 ? "GitHub's answer could not be read" : refusal(r, "");
                return c;
            }
            // GitHub does not know this build's commit (made with commits of its own): the numbers decide.
            c.ok = true;
            c.upToDate = !ownName.empty() && ownName == c.latestName;
            return c;
        }
        const std::string status = cmp.str("status");
        if (status == "identical" || status == "behind")
        {
            c.ok = c.upToDate = true;
            return c;
        }
        c.ok = true;
        c.count = std::max(1, static_cast<int>(cmp.num("ahead_by")));
        // (oldest first in GitHub's answer, at most 250 of them)
        if (const Json *commits = cmp.get("commits"); commits && commits->type == Json::Array)
        {
            for (auto it = commits->items.rbegin(); it != commits->items.rend(); ++it)
            {
                const std::string sha = it->str("sha");
                const Json *commit = it->get("commit");
                const Json *parents = it->get("parents");
                if (sha.empty() || !commit)
                    continue;
                if (parents && parents->type == Json::Array && parents->items.size() > 1) // (merges: as git log --no-merges)
                    continue;
                std::string subject = commit->str("message");
                subject = trimmed(subject.substr(0, subject.find('\n')));
                c.changes.push_back(sha.substr(0, 7) + "\t" + subject);
            }
        }
        return c;
    }

    bool runningUnderWine()
    {
#if defined(_WIN32)
        static const bool wine = []
        {
            const HMODULE ntdll = GetModuleHandleW(L"ntdll.dll");
            return ntdll && GetProcAddress(ntdll, "wine_get_version") != nullptr;
        }();
        return wine;
#else
        return false; // (a native build is not run by Wine)
#endif
    }
}
