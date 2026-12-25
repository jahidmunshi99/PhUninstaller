# Test set for the matching

Every file is a made-up computer. No real person's scan is ever added here.

```text
system windows                          or: system mac
app Name | publisher | folder | identifier
user app Name | …                       installed only for the user
hidden app Name | …                     an app of the system
app Name | … | id | store | C:\folder     a package of the Store, and the folder of another program
                                        that it works from
link C:\folder => D:\place              the folder is a link
starts C:\a.lnk => C:\b.exe             what a shortcut starts
app elsewhere Name | …                  an app outside the places of the list
broken app Name | …                     only the entry in the list is left
removed app Name | …                    the history says that it was removed
runs C:\folder\a.exe                    a program that runs, or that the system starts
leftovers                               the leftovers of all apps; "leftovers expert" in Expert mode
remove Name                             the app whose plan is made; "remove 2 Name" for the second
<path> => tick                          exact, and ticked
<path> => shared Name                   listed, names the other app, not ticked
<path> => data                          exact, but it may hold data of the user, not ticked
<path> => likely | weak                 listed, not ticked
<path> => none                          not listed
<path> => missed                        belongs to the app, but the rules do not find it
```

After `leftovers`:

```text
<path> => removed Name | broken Name | missing Shortcut | no app com.example.app | unknown
```

None of them may be ticked, and the test stops if one is.

A folder and a hidden app may leave fields empty. A path that starts with `HKCU\` or `HKLM\` is a registry key. A computer can have several `remove` blocks. Everything that is listed must be in the block, so a new wrong item is noticed.

The test fails for every difference. `missed` lines are counted and printed.
