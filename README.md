<h1 align="center">TortoiseSVN - Shell-Integrated Subversion Client for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-23a5d5?style=flat" alt="Release v1.0"></p>

<p align="center"><i>TortoiseSVN - Subversion client, Explorer icon overlays, commit dialog, repository browser</i></p>

<p align="center"><img src="./assets/cover.png" alt="TortoiseSVN on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Installer</h2>

<p align="center">
  <a href="https://clarkomkar.github.io/tortoisesvn/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About TortoiseSVN
​
TortoiseSVN is a Subversion (SVN) client that plugs directly into Windows Explorer, exposing version control operations through context menus and icon overlays. It is developed by the TortoiseSVN project and distributed as free open-source software under the GNU GPL.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 7 SP1 | Windows 10 or 11 (64-bit) |
| CPU | 1 GHz x86 or x64 | 2 GHz dual-core or better |
| RAM | 2 GB | 8 GB |
| Network | Any connection to an SVN server over http, https, svn, or file | LAN or broadband with stable latency |
| Storage | 200 MB free for install plus working copy space | SSD with headroom for large working copies |
| Shell | Windows Explorer with shell extension enabled | 64-bit Explorer with matching 64-bit install |

## Recipes

### Recipe 1: Check out a repository into a working folder

Create a local working copy tied to a remote SVN URL.

1. Open File Explorer, right-click the empty target folder, and choose **SVN Checkout**.
2. Paste the repository URL and confirm the checkout directory.
3. Set depth or revision options if you need a sparse or pinned checkout.
4. Click **OK** and enter credentials when prompted.

**Gotcha:** Checking out into a folder that already contains an `.svn` directory from another repository will confuse the client; use a clean folder.
​
### Recipe 2: Commit changed files with a log message

Send your local edits back to the repository.

1. Right-click the working copy root and choose **SVN Commit**.
2. In the commit dialog, tick only the files you intend to send.
3. Type a log message in the text box, optionally picking a saved message template.
4. Click **OK** and confirm the post-commit result window.

**Gotcha:** Unticked files remain modified locally and will reappear on the next commit; do not assume a partial commit clears the whole change set.

### Recipe 3: Revert an accidental edit to a single file

Discard local modifications and restore the pristine repository version.
​
1. Right-click the edited file in Explorer and choose **TortoiseSVN > Revert**.
2. In the revert dialog, confirm the file is checked in the list.
3. Click **OK** to restore it to its base revision.

**Gotcha:** Revert discards uncommitted work immediately with no recycle bin recovery, so copy the file aside first if you are unsure.

### Recipe 4: Resolve a merge conflict on a text file

Clear conflicted markers after an update or merge.

1. Right-click the conflicted file (overlay shows a red exclamation) and choose **Edit Conflicts**.
2. In TortoiseMerge, accept, reject, or edit each conflicting block.
3. Save the merged result and close TortoiseMerge.
4. Right-click the file and choose **TortoiseSVN > Resolved**, then commit.

**Gotcha:** You must mark the file resolved before committing, otherwise SVN refuses to send it and reports the tree as still conflicted.

### Recipe 5: Browse repository history and blame a line

Inspect revisions and trace who changed a specific line.

1. Right-click the file and choose **TortoiseSVN > Show Log** to list revisions.
2. Select a revision and view changed paths or the diff in the lower pane.
3. For line authorship, right-click the file and choose **TortoiseSVN > Blame**.
4. Hover or click a blamed line to jump to its originating revision.

**Gotcha:** Blame on a file that was renamed follows history only if you enable the "stop on copy/rename" toggle in the blame dialog.

### Recipe 6: Create and switch to a branch

Make a parallel line of development and move your working copy onto it.

1. Right-click the working copy and choose **TortoiseSVN > Branch/Tag**.
2. Set the **To URL** to the new branch path under `branches/`.
3. Choose **Working copy** or a specific revision as the source, then click **OK**.
4. Right-click the working copy and choose **TortoiseSVN > Switch**, pointing at the new branch URL.

**Gotcha:** Creating the branch does not move your working copy; until you run Switch, commits still land on the original trunk.

## FAQ

### Why do my icon overlays not appear in Explorer?

Windows limits the number of registered shell overlay handlers, and other sync tools often claim the first slots. Use the TortoiseSVN settings under **Icon Overlays** to change the overlay status cache or reorder handlers, then restart Explorer.

### How do I clean up a working copy that SVN reports as locked?

Run **TortoiseSVN > Clean up** on the working copy root and enable the option to break locks. This clears stale `wc.db` lock entries left by interrupted operations, which a plain revert will not remove.
​
### Can TortoiseSVN work against a repository I only reach over HTTPS with a self-signed certificate?

Yes. On first access the certificate prompt appears, and you can accept it permanently for that server. Manage stored exceptions later via **Settings > Saved Data > Authentication**.

### What is the difference between Update and Check for Modifications?

**SVN Update** pulls server changes into your working copy, while **Check for Modifications** only lists local and remote differences without transferring anything. Use the latter before a commit to review exactly what will change.

## Notes

TortoiseSVN is a project of the TortoiseSVN development team and is not affiliated with Microsoft or the Apache Software Foundation. Subversion is an Apache project, and Windows is a trademark of Microsoft Corporation. Feature names and dialog layouts may differ between TortoiseSVN releases.

<!-- m:a707b3e518 -->
