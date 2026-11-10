package com.orderflow.examples;

import com.orderflow.bindings.OrderflowEngine;

/** Engine-independent native discovery smoke, optionally checking Nasdaq build availability. */
public final class WireProfileDiscoveryExample {
    private WireProfileDiscoveryExample() {}

    /**
     * Verifies the library named by args[0] and prints its inventory JSON.
     * @param args native library path, then optional expected Nasdaq compiled boolean
     */
    public static void main(String[] args) {
        if (args.length < 1 || args.length > 2) {
            throw new IllegalArgumentException("usage: WireProfileDiscoveryExample library [true|false]");
        }
        Boolean compiled = args.length == 2 ? Boolean.valueOf(args[1]) : null;
        System.out.println(verify(args[0], compiled));
    }

    static String verify(String nativePath, Boolean nasdaqCompiled) {
        String inventory = OrderflowEngine.wireProfileInventory(nativePath);
        require(inventory.contains("\"schema_version\":1"), "inventory schema");
        require(inventory.contains("\"total_count\":3"), "inventory count");
        String[] identifiers = {
            "nasdaq-totalview-itch5-soupbintcp", "nasdaq-totalview-itch5-moldupd64",
            "cme-mdp3-channel310-mbp-template46"
        };
        for (String id : identifiers) {
            for (int attempt = 0; attempt < 2; attempt++) {
                String profile = OrderflowEngine.wireProfile(id, nativePath);
                require(profile.contains("\"profile_id\":\"" + id + "\""), "exact profile");
                require(profile.contains("\"quality\":\"experimental\""), "maturity");
                require(profile.contains("\"evidence\":["), "evidence");
                require(profile.contains("\"limitations\":["), "limits");
                require(profile.contains("\"supports_snapshot_recovery\":false"), "recovery claim");
                if (id.startsWith("nasdaq") && nasdaqCompiled != null) {
                    require(profile.contains("\"compiled\":" + nasdaqCompiled), "Nasdaq build feature");
                }
            }
        }
        for (String unknown : new String[] {"unknown", "用户\"\n", identifiers[0].toUpperCase(java.util.Locale.ROOT), " " + identifiers[0]}) {
            require(OrderflowEngine.wireProfile(unknown, nativePath).contains("\"profile\":null"), "unknown ID");
        }
        for (String invalid : new String[] {null, "", "prefix\0suffix", "\uD800"}) {
            try {
                OrderflowEngine.wireProfile(invalid, "/missing/orderflow-library");
                throw new IllegalStateException("accepted malformed profile identifier");
            } catch (IllegalArgumentException expected) {
                // Input validation must precede library loading or native string conversion.
            }
        }
        require(OrderflowEngine.adapterInventory(nativePath).contains("\"total_count\":4"), "legacy inventory");
        return inventory;
    }

    private static void require(boolean condition, String message) {
        if (!condition) { throw new IllegalStateException("wire-profile discovery: " + message); }
    }
}
