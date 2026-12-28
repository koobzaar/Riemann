# Records real backend responses for the client's contract tests.
# Needs a running backend, and its access key when it is hosted. Writes crates/core/tests/fixtures/api/*.json.
param([string]$Backend = "http://127.0.0.1:8000", [string]$Key = "")
$ErrorActionPreference = "Stop"
$out = Join-Path $PSScriptRoot "..\crates\core\tests\fixtures\api"
New-Item -ItemType Directory -Force $out | Out-Null

# -OutFile keeps the response bytes: Windows PowerShell 5.1 would decode JSON without a charset
# as ISO-8859-1 and corrupt the Portuguese names.
$headers = if ($Key) { @{ "X-Riemann-Key" = $Key } } else { @{} }

function Save($name, $method, $path, $body) {
    $uri = "$Backend$path"
    $dest = Join-Path $out "$name.json"
    if ($method -eq "GET") {
        Invoke-WebRequest -UseBasicParsing $uri -Headers $headers -OutFile $dest
    } else {
        $json = $body | ConvertTo-Json -Depth 10 -Compress
        Invoke-WebRequest -UseBasicParsing $uri -Headers $headers -Method Post -ContentType "application/json; charset=utf-8" `
            -Body ([Text.Encoding]::UTF8.GetBytes($json)) -OutFile $dest
    }
    Write-Host "$name ($((Get-Item $dest).Length) bytes)"
}

$enemies = @(
    @{ champion_id = "jinx"; item_ids = @("infinity_edge", "berserker_s_greaves") },
    @{ champion_id = "zed"; item_ids = @("youmuu_s_ghostblade") },
    @{ champion_id = "lux"; item_ids = @("luden_s_companion") },
    @{ champion_id = "leona"; item_ids = @() },
    @{ champion_id = $null; item_ids = @() }
)
$stats = @{ armor = 62.0; magic_resist = 44.5; max_health = 2310.0 }

Save "health" GET "/health"
Save "live_mapping_aram_mayhem" GET "/v1/catalog/live-mapping?mode=aram_mayhem"
Save "live_mapping_arena" GET "/v1/arena/catalog"
$arena = Get-Content -Raw -LiteralPath (Join-Path $out "..\arena_request.json") | ConvertFrom-Json
Save "arena_preparation" POST "/v1/arena/recommend" $arena
$arena | Add-Member NoteProperty offer @(@{title="Promessa Empírea"}, @{title="Fenda Dimensional"}, @{title="Manto da Noite Estrelada"})
Save "arena_offer" POST "/v1/arena/recommend" $arena
$arena.offer = @(@{title="Armor Shard +18"}, @{title="Health Shard +100"}, @{title="Attack Damage Shard +9"})
Save "arena_stat" POST "/v1/arena/recommend" $arena
$arena.offer = @(@{title="ADAPt"}, @{title="Gamba Anvil"}, @{title="Matryoshka"})
Save "arena_augment" POST "/v1/arena/recommend" $arena
$arena.round = 8
$arena.offer = @(@{title="Aprimoramentos de nível"}, @{title="Recebe um espaço de Aprimoramento"},
    @{title="Recebe uma Bigorna de Atributo Prismática"})
Save "arena_event" POST "/v1/arena/recommend" $arena
$arena.offer = @(@{title="Golpes Velozes"}, @{title="Canhão de Vidro"}, @{title="Zelote"})
$arena | Add-Member NoteProperty removal $true
Save "arena_removal" POST "/v1/arena/recommend" $arena
Save "resolve_augment" POST "/v1/resolve/augment" @{ mode = "aram_mayhem"; locale = "pt_br"; text = "Inventor Apex" }
Save "resolve_augment_unresolved" POST "/v1/resolve/augment" @{ mode = "aram_mayhem"; locale = "pt_br"; text = "Cora sem do" }
# Two augments are called "Ataque Duplo": the text, here with a typo, cannot say which.
Save "resolve_augment_ambiguous" POST "/v1/resolve/augment" @{ mode = "aram_mayhem"; locale = "pt_br"; text = "Ataque Dupio" }
Save "items_opening" POST "/v1/recommend/items" @{
    mode = "aram_mayhem"; champion_id = "ryze"; current_items = @(); item_pool = "shop"; plan_depth = 3
    top_k = 5; locale = "pt_br"; chosen_augments = @("apex_inventor"); enemies = $enemies; player_stats = $stats
}
Save "items_post_core" POST "/v1/recommend/items" @{
    mode = "aram_mayhem"; champion_id = "ryze"; item_pool = "shop"; continue_after_core = $true; plan_depth = 3
    current_items = @("seraph_s_embrace", "rod_of_ages", "rabadon_s_deathcap", "sapphire_crystal", "amplifying_tome", "glowing_mote")
    top_k = 5; locale = "pt_br"; enemies = $enemies; player_stats = $stats; current_gold = 2600
}
Save "items_boots" POST "/v1/recommend/items" @{
    mode = "aram_mayhem"; champion_id = "ryze"; item_pool = "boots"; top_k = 50; locale = "en_us"
    current_items = @("rod_of_ages"); enemies = $enemies; player_stats = $stats
}
Save "augments" POST "/v1/recommend/augments" @{
    mode = "aram_mayhem"; champion_id = "ryze"; slot_index = 2; chosen_augments = @("archmage")
    offered_augments = @("apex_inventor", "big_brain", "adapt"); current_items = @("rod_of_ages")
    locale = "pt_br"; top_item_pivots_k = 1
}
