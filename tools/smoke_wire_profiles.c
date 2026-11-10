/* Native consumer check: compile against orderflow.h and the built shared library. */
#include "orderflow.h"
#include <assert.h>
#include <stdint.h>
#include <string.h>

int main(void) {
    const char* inventory = NULL;
    uint32_t inventory_len = 0;
    assert(of_get_wire_profile_inventory_json(&inventory, &inventory_len) == OF_OK);
    assert(inventory != NULL && strlen(inventory) == inventory_len);
    assert(strstr(inventory, "\"schema_version\":1") != NULL);
    assert(strstr(inventory, "nasdaq-totalview-itch5-soupbintcp") != NULL);
    assert(strstr(inventory, "cme-mdp3-channel310-mbp-template46") != NULL);

    const char* profile = NULL;
    uint32_t profile_len = 0;
    assert(of_get_wire_profile_json("cme-mdp3-channel310-mbp-template46",
                                   &profile, &profile_len) == OF_OK);
    assert(strlen(profile) == profile_len);
    assert(strstr(profile, "\"compiled\":true") != NULL);
    assert(strstr(profile, "\"quality\":\"experimental\"") != NULL);
    of_string_free(profile);

    assert(of_get_wire_profile_json("unknown", &profile, &profile_len) == OF_OK);
    assert(strstr(profile, "\"profile\":null") != NULL);
    of_string_free(profile);

    const char* sentinel = "unchanged";
    profile = sentinel;
    profile_len = 123;
    assert(of_get_wire_profile_json(NULL, &profile, &profile_len) == OF_ERR_INVALID_ARG);
    assert(profile == sentinel && profile_len == 123);
    assert(of_get_wire_profile_inventory_json(NULL, &profile_len) == OF_ERR_INVALID_ARG);
    assert(profile_len == 123);
    of_string_free(inventory);
    return 0;
}
