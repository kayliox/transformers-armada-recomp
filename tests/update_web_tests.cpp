// The update check without git (transformers/src/update_web.cpp), on its own: no game, no runtime.
// Build and run (a Developer PowerShell for Visual Studio, in port\):
//   cl /nologo /std:c++20 /EHsc /W4 /Itransformers\src tests\update_web_tests.cpp transformers\src\update_web.cpp /Fe:out\update_web_tests.exe
//   out\update_web_tests.exe           # GitHub's answers made up here: no network
//   out\update_web_tests.exe --live    # also asks GitHub itself about the public repository (network)
#include "update_web.h"

#include <cstdio>
#include <filesystem>
#include <fstream>
#include <map>
#include <stdexcept>
#include <string>

namespace fs = std::filesystem;
using namespace update_web;

namespace
{
    int g_failed = 0;
    void expect(bool ok, const char *what)
    {
        std::printf("%s  %s\n", ok ? "ok  " : "FAIL", what);
        if (!ok)
            ++g_failed;
    }

    const std::string kLatest = "ac5d0b234590697f1ef6a24580dd2436fca77a53";
    const std::string kBuilt = "366aa29430a324b2ad3b1481da29913dd94f935a";

    // Answers by "host path"; anything else is a 404.
    Fetch fake(std::map<std::string, Response> answers, std::vector<std::string> *asked = nullptr)
    {
        return [answers, asked](const std::string &host, const std::string &path, const std::string &) -> Response
        {
            if (asked)
                asked->push_back(host + path);
            auto it = answers.find(host + path);
            return it != answers.end() ? it->second : Response{404, "{\"message\":\"Not Found\"}", ""};
        };
    }

    const char *kApi = "api.github.com/repos/kayliox/transformers-armada-recomp";
    const char *kRaw = "raw.githubusercontent.com/kayliox/transformers-armada-recomp/";

    std::string compareJson(const char *status, int ahead)
    {
        // (oldest first, as GitHub sends them; a merge, a version bump, an escaped character)
        return std::string("{\"status\": \"") + status + "\", \"ahead_by\": " + std::to_string(ahead) +
               ", \"behind_by\": 0, \"commits\": ["
               "{\"sha\": \"1111111aaaa\", \"parents\": [{\"sha\": \"x\"}], \"commit\": {\"message\": \"0.4.0: older change\\n\\nbody\"}},"
               "{\"sha\": \"2222222bbbb\", \"parents\": [{\"sha\": \"x\"}, {\"sha\": \"y\"}], \"commit\": {\"message\": \"Merge branch dev\"}},"
               "{\"sha\": \"3333333cccc\", \"parents\": [{\"sha\": \"x\"}], \"commit\": {\"message\": \"0.6.9: newest \\u00e9 \\\"fix\\\"\"}}"
               "]}";
    }

    Repo publicRepo() { return Repo{"kayliox", "transformers-armada-recomp", "main"}; }

    void urls()
    {
        std::string o, n;
        expect(parseGithubUrl("https://github.com/kayliox/transformers-armada-recomp", o, n) && o == "kayliox" && n == "transformers-armada-recomp",
              "https address");
        expect(parseGithubUrl("https://github.com/kayliox/transformers-armada-recomp.git/", o, n) && n == "transformers-armada-recomp",
              "https address with .git and a slash");
        expect(parseGithubUrl("git@github.com:ravioli-gh/transformers-armada-recomp.git", o, n) && o == "ravioli-gh", "ssh address");
        expect(parseGithubUrl("ssh://git@github.com/a/b", o, n) && o == "a" && n == "b", "ssh:// address");
        expect(parseGithubUrl("https://someone@github.com/a/b.git", o, n) && o == "a" && n == "b", "address with a sign-in name");
        expect(!parseGithubUrl("https://gitlab.com/a/b", o, n), "not GitHub");
        expect(!parseGithubUrl("https://github.com/a", o, n), "no repository name");
        expect(!parseGithubUrl("C:/repos/game", o, n), "a local folder");
    }

    void repoFiles()
    {
        const fs::path dir = fs::temp_directory_path() / "update_web_tests_repo";
        std::error_code ec;
        fs::remove_all(dir, ec);
        fs::create_directories(dir / ".git");
        std::ofstream(dir / ".git" / "HEAD") << "ref: refs/heads/main\n";
        std::ofstream(dir / ".git" / "config") << "[core]\n\turl = wrong\n[remote \"upstream\"]\n\turl = https://github.com/x/y\n"
                                                  "[remote \"origin\"]\n\turl = https://github.com/kayliox/transformers-armada-recomp.git\n"
                                                  "\tfetch = +refs/heads/*:refs/remotes/origin/*\n";
        Repo r;
        std::string error;
        expect(readRepo(dir, r, error) && r.owner == "kayliox" && r.name == "transformers-armada-recomp" && r.branch == "main",
              "origin and branch read from .git");
        std::ofstream(dir / ".git" / "HEAD") << kBuilt << "\n";
        expect(readRepo(dir, r, error) && r.branch == "main", "a detached HEAD checks main");
        std::ofstream(dir / ".git" / "config") << "[remote \"origin\"]\n\turl = https://example.com/game.git\n";
        expect(!readRepo(dir, r, error) && error.find("GitHub") != std::string::npos, "an origin elsewhere says why");
        fs::remove_all(dir, ec);
    }

    void checks()
    {
        const std::string commits = std::string(kApi) + "/commits/main";
        const std::string version = std::string(kRaw) + kLatest + "/VERSION";
        const std::string compare = std::string(kApi) + "/compare/" + kBuilt + "..." + kLatest;

        {
            Result r = check(publicRepo(), kBuilt, "", "", "0.3.8",
                             fake({{commits, {200, kLatest + "\n", ""}}, {version, {200, "0.6.9\n", ""}}, {compare, {200, compareJson("ahead", 27), ""}}}));
            expect(r.ok && !r.upToDate && r.latest == kLatest && r.latestName == "0.6.9" && r.count == 27, "a newer version: number and count");
            expect(r.changes.size() == 2 && r.changes[0] == "3333333\t0.6.9: newest \xC3\xA9 \"fix\"" && r.changes[1] == "1111111\t0.4.0: older change",
                  "changes newest first, merges left out, first line only, escapes read");
        }
        {
            Result r = check(publicRepo(), kLatest, "", "", "0.6.9", fake({{commits, {200, kLatest, ""}}, {version, {200, "0.6.9", ""}}}));
            expect(r.ok && r.upToDate, "the build is the newest commit: up to date, no compare asked");
        }
        {
            Result r = check(publicRepo(), kBuilt, "", "", "0.3.8",
                             fake({{commits, {200, kLatest, ""}}, {compare, {200, compareJson("behind", 0), ""}}}));
            expect(r.ok && r.upToDate, "a build after the branch's commit: up to date");
        }
        {
            // (SetUpAt newer than the build and the same as the branch: up to date without a compare)
            Result r = check(publicRepo(), kBuilt, kLatest, "", "0.3.8", fake({{commits, {200, kLatest, ""}}}));
            expect(r.ok && r.upToDate, "SetUpAt at the branch's commit: up to date");
        }
        {
            const std::string setUpAt = "5555555555555555555555555555555555555555";
            std::vector<std::string> asked;
            Result r = check(publicRepo(), kBuilt, setUpAt, "", "0.3.8",
                             fake({{commits, {200, kLatest, ""}},
                                   {std::string(kApi) + "/compare/" + kBuilt + "..." + setUpAt, {200, "{\"status\":\"ahead\",\"ahead_by\":3,\"commits\":[]}", ""}},
                                   {std::string(kApi) + "/compare/" + setUpAt + "..." + kLatest, {200, compareJson("ahead", 5), ""}}},
                                  &asked));
            expect(r.ok && r.count == 5 && asked.size() == 4, "SetUpAt after the build: counted from SetUpAt");
        }
        {
            // (a build with commits of its own: GitHub does not know it)
            Result same = check(publicRepo(), kBuilt, "", "", "0.6.9", fake({{commits, {200, kLatest, ""}}, {version, {200, "0.6.9", ""}}}));
            Result older = check(publicRepo(), kBuilt, "", "", "0.6.8", fake({{commits, {200, kLatest, ""}}, {version, {200, "0.6.9", ""}}}));
            expect(same.ok && same.upToDate && older.ok && !older.upToDate && older.count == 0, "a build GitHub does not know: the numbers decide");
        }
        {
            Result r = check(publicRepo(), kBuilt, "", "port/", "0.3.8",
                             fake({{commits, {200, kLatest, ""}}, {std::string(kRaw) + kLatest + "/port/VERSION", {200, "0.6.9", ""}},
                                   {compare, {200, compareJson("ahead", 1), ""}}}));
            expect(r.ok && r.latestName == "0.6.9", "VERSION in port/ for a repository that holds the game's folder");
        }
        {
            Result r = check(publicRepo(), kBuilt, "", "", "", fake({{commits, {403, "{\"message\":\"API rate limit exceeded\"}", ""}}}));
            expect(!r.ok && r.error.find("too many checks") != std::string::npos, "GitHub's hourly limit says so");
            r = check(publicRepo(), kBuilt, "", "", "", fake({}));
            expect(!r.ok && r.error.find("no branch main") != std::string::npos, "a missing branch says so");
            r = check(publicRepo(), kBuilt, "", "", "", fake({{commits, {0, "", "GitHub could not be found (no network?)"}}}));
            expect(!r.ok && r.error.find("no network") != std::string::npos, "no network says so");
            r = check(publicRepo(), kBuilt, "", "", "", fake({{commits, {200, "<html>", ""}}}));
            expect(!r.ok, "an answer that is not a commit is refused");
            r = check(publicRepo(), kBuilt, "", "", "", fake({{commits, {200, kLatest, ""}}, {compare, {200, "{\"status\": ", ""}}}));
            expect(!r.ok && r.error.find("could not be read") != std::string::npos, "a cut-off answer is refused");
        }
        {
            std::vector<std::string> asked;
            check(publicRepo(), kBuilt, "", "", "", fake({}, &asked));
            Repo branch{"o", "r", "feature/web check"};
            check(branch, kBuilt, "", "", "", fake({}, &asked));
            expect(asked.size() == 2 && asked[1] == "api.github.com/repos/o/r/commits/feature/web%20check", "a branch name in the address");
        }
    }

    void live()
    {
        std::printf("-- live: GitHub, the public repository, as a 0.3.8 build\n");
        Result r = check(publicRepo(), kBuilt, "", "", "0.3.8");
        std::printf("   ok=%d upToDate=%d latest=%s name=%s count=%d error=%s\n", r.ok, r.upToDate, r.latest.c_str(), r.latestName.c_str(), r.count,
                    r.error.c_str());
        for (size_t i = 0; i < r.changes.size() && i < 5; ++i)
            std::printf("   %s\n", r.changes[i].c_str());
        expect(r.ok && !r.upToDate && r.count > 0 && !r.latestName.empty() && !r.changes.empty(), "live: a 0.3.8 build sees a newer version");
        Result same = check(publicRepo(), r.latest, "", "", r.latestName);
        expect(same.ok && same.upToDate, "live: the newest build is up to date");
    }
}

int main(int argc, char **argv)
{
    urls();
    repoFiles();
    checks();
    if (argc > 1 && std::string(argv[1]) == "--live")
        live();
    std::printf("%s\n", g_failed ? "FAILED" : "all passed");
    return g_failed ? 1 : 0;
}
