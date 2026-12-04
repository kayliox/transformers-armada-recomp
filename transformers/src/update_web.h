#pragma once
// The update check without git (updates.cpp): for a copy where git cannot be started - the game run
// under Proton / Wine on a Steam Deck or another Linux PC, where the system's git is a Linux program the
// Windows game cannot start, or a Windows PC whose Git was removed. It asks GitHub over HTTPS (WinHTTP,
// which Wine has too), signed in to nothing:
//   1. api.github.com /repos/<owner>/<name>/commits/<branch> (the sha only): the branch's newest commit;
//   2. raw.githubusercontent.com /<owner>/<name>/<commit>/<folder>VERSION: its number;
//   3. api.github.com /repos/<owner>/<name>/compare/<built>...<commit>: how many commits the build
//      lacks, and their subjects.
// GitHub allows 60 API requests an hour from one address without a sign-in; a check uses two (three
// when .setup.json's SetUpAt is newer than the build), and the game checks every 4 hours.
// The repository and branch come from the copy's own .git (origin's address, HEAD), read as files.
// No dependency on the runtime: tests/update_web_tests.cpp builds it on its own.

#include <filesystem>
#include <functional>
#include <string>
#include <vector>

namespace update_web
{
    struct Repo
    {
        std::string owner, name, branch;
    };

    // "https://github.com/o/r(.git)", "git@github.com:o/r.git", "ssh://git@github.com/o/r": owner and
    // name; false for an address that is not a GitHub repository.
    bool parseGithubUrl(const std::string &url, std::string &owner, std::string &name);

    // origin's address in the copy's .git/config and the branch in .git/HEAD ("main" when detached).
    bool readRepo(const std::filesystem::path &repoRoot, Repo &out, std::string &error);

    struct Response
    {
        int status = 0;    // HTTP status; 0 when no answer came
        std::string body;
        std::string error; // why there was no answer
    };
    // GET https://<host><path> with that Accept header.
    using Fetch = std::function<Response(const std::string &host, const std::string &path, const std::string &accept)>;
    Response httpsGet(const std::string &host, const std::string &path, const std::string &accept);

    struct Result
    {
        bool ok = false;
        std::string error;
        bool upToDate = false;
        std::string latest;     // the branch's newest commit
        std::string latestName; // the VERSION file's text there, trimmed ("" when it has none)
        int count = 0;          // commits the build lacks (0: not known)
        std::vector<std::string> changes; // "hash\tsubject", newest first
    };

    // `built`: the commit the exe was built from; `setUpAt`: .setup.json's SetUpAt (an update that
    // needed no build), or ""; `versionFolder`: "" or "port/" (where VERSION is in the repository);
    // `ownName`: this build's number (a build GitHub does not know - local commits - is up to date
    // when the branch has the same number).
    Result check(const Repo &repo, const std::string &built, const std::string &setUpAt, const std::string &versionFolder,
                 const std::string &ownName, const Fetch &fetch = httpsGet);

    // Run by Wine (Proton): ntdll has wine_get_version.
    bool runningUnderWine();
}
