An utility for migrating a minecraft's player data across uuids

```
Usage: worldmigrate [OPTIONS] <LEVEL_PATH>

Arguments:
  <LEVEL_PATH>  Path to the world folder

Options:
  -i, --input <INPUT>                Specify the input UUID directly
  -o, --output <OUTPUT>              Specify the output UUID directly
      --from-mojang <FROM_MOJANG>    Resolve input UUID from a Mojang account username
      --from-offline <FROM_OFFLINE>  Resolve input UUID from an offline account username
      --to-mojang <TO_MOJANG>        Resolve output UUID to a Mojang account username
      --to-offline <TO_OFFLINE>      Resolve output UUID to an offline account username
      --in-place                     Modify files directly in place
      --overwrite                    Overwrite existing UUIDs with new data instead of skipping
  -r, --reverse                      Reverse the mapping from the file (only useful with --in-place)
  -f, --file <FILE>                  Provide a JSON file with UUID mappings
  -h, --help                         Print help

```

Examples
---

Migrating player data from an offline username to its Mojang account equivalent:  
`worldmigrate --from-offline alikindsys --to-mojang alikindsys .`


Given the file `mapping.json`:
```json
{
  "3984dfa8-5b4f-3cf4-bbd1-1d497b1220ab":"0193131f-f314-7543-b5cf-0c711eedab83",
  "9849696b-634f-3ac4-809e-aa95e6c75bb1":"0193131f-f6e0-7da6-9848-6d9a13aa43d6",
  "522d37eb-fa0e-3cdb-aff8-b3f655c7c0a1":"0193131f-edaf-7820-9a80-f00710bc51f6"
}
```

Migrating multiple player data files using a UUID mapping file:  
`worldmigrate -f mapping.json .`

Migrating multiple player data files using a UUID mapping file, overwriting in place:  
`worldmigrate -f mapping.json . --in-place`

### Notice: *It is not recommended to use `--in-place` unless you know what you're doing, as this could risk data corruption if you were to input mistyped (but valid) uuids.*
In-place world data modification **replaces** the uuids whenever they can be found, keeping file sizes identical, that replacement can be done: 
- Inside anvil files `.mca` for entity data (eg: pet ownership, enderpearls)
- Moving nbt file names for `playerdata` / `modplayerdata`
- Inside said nbt files (Heuristic based, best-effort)
- JSON key replacement for advancements/statistics

This feature really is targeted at *server admins* with `>1` players to be migrated, since they would **most likely** be doing that on a copy of the backup of the server map, and *not running that on prod*. 

Players are encouraged to use `--[to/from]` commands to change only *their* userdata, for the cases where the server provides an map backup that has your player data "missing" (eg. server is ran on offline mode, you have an mojang account). 

### A note about `--file` and `--reverse`
Mapping `--file`s are a convenience feature for easier scripting when massively migrating UUIDs.

`--reverse` is only useful if the **original forward migration was done in-place**. If both the OLD_UUID and NEW_UUID exist in the data (as happens with cloned migrations), applying a reverse mapping will **skip those entries**. This tool never updates existing UUIDs unless explicitly told to with `--overwrite`.

The purpose of `--reverse` is to support server owners who use different `uuid <-> username` mappings (e.g., mixed-mode authentication or custom auth servers). It allows them to distribute map saves to players using the UUIDs most accessible to them (offline or Mojang).
