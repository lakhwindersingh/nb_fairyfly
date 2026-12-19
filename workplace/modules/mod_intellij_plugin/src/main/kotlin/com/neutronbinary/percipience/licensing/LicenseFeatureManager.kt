package com.neutronbinary.percipience.licensing

import java.io.File
import java.time.Instant

enum class LicenseTier(val id: String, val displayName: String) {
    FREE("plan_free", "Free"),
    TEAM("plan_team", "Team"),
    BUSINESS("plan_business", "Business"),
    ENTERPRISE("plan_enterprise", "Enterprise");

    companion object {
        fun parse(raw: String?): LicenseTier {
            return when (raw?.trim()?.lowercase()) {
                "enterprise", "plan_enterprise" -> ENTERPRISE
                "business", "plan_business" -> BUSINESS
                "team", "plan_team" -> TEAM
                else -> FREE
            }
        }
    }
}

data class LicenseFeatureSet(
    val tier: LicenseTier,
    val tenantId: String?,
    val licenseId: String?,
    val controlCenterUrl: String?,
    val maxWorktrees: Int,
    val customAgents: Boolean,
    val sealedNbpack: Boolean,
    val multiCloud: Boolean,
    val swarmFleet: Boolean,
    val cbacTokens: Boolean
) {
    fun isFeatureEnabled(featureKey: String): Boolean {
        return when (featureKey) {
            "custom_agents" -> customAgents
            "sealed_nbpack" -> sealedNbpack
            "multi_cloud" -> multiCloud
            "swarm_fleet" -> swarmFleet
            "cbac_tokens" -> cbacTokens
            else -> true
        }
    }
}

object LicenseFeatureManager {
    private val STRING_FIELD_REGEX = { field: String ->
        Regex(""""$field"\s*:\s*"([^"]*)"""")
    }
    private val BOOL_FIELD_REGEX = { field: String ->
        Regex(""""$field"\s*:\s*(true|false)""")
    }

    fun featuresForTier(
        tier: LicenseTier,
        tenantId: String? = null,
        licenseId: String? = null,
        controlCenterUrl: String? = null
    ): LicenseFeatureSet {
        return when (tier) {
            LicenseTier.FREE -> LicenseFeatureSet(
                tier = tier,
                tenantId = tenantId,
                licenseId = licenseId,
                controlCenterUrl = controlCenterUrl,
                maxWorktrees = 1,
                customAgents = false,
                sealedNbpack = false,
                multiCloud = false,
                swarmFleet = false,
                cbacTokens = false
            )
            LicenseTier.TEAM -> LicenseFeatureSet(
                tier = tier,
                tenantId = tenantId,
                licenseId = licenseId,
                controlCenterUrl = controlCenterUrl,
                maxWorktrees = 5,
                customAgents = true,
                sealedNbpack = false,
                multiCloud = false,
                swarmFleet = true,
                cbacTokens = false
            )
            LicenseTier.BUSINESS -> LicenseFeatureSet(
                tier = tier,
                tenantId = tenantId,
                licenseId = licenseId,
                controlCenterUrl = controlCenterUrl,
                maxWorktrees = 25,
                customAgents = true,
                sealedNbpack = true,
                multiCloud = false,
                swarmFleet = true,
                cbacTokens = true
            )
            LicenseTier.ENTERPRISE -> LicenseFeatureSet(
                tier = tier,
                tenantId = tenantId,
                licenseId = licenseId,
                controlCenterUrl = controlCenterUrl,
                maxWorktrees = Int.MAX_VALUE,
                customAgents = true,
                sealedNbpack = true,
                multiCloud = true,
                swarmFleet = true,
                cbacTokens = true
            )
        }
    }

    fun resolveForWorkspace(basePath: String?): LicenseFeatureSet {
        if (basePath.isNullOrBlank()) {
            return featuresForTier(LicenseTier.FREE)
        }
        val root = File(basePath)
        val candidates = mutableListOf<File>()

        val keysDir = File(root, ".nb/keys")
        if (keysDir.isDirectory) {
            keysDir.listFiles { f -> f.isFile && f.extension == "nblic" }
                ?.sortedBy { it.name }
                ?.let { candidates.addAll(it) }
        }
        candidates.add(File(root, "tenant_license.nblic"))
        candidates.add(File(root, ".nb/tenant_license.json"))
        candidates.add(File(root, "tenant_license.json"))

        val licenseFile = candidates.firstOrNull { it.isFile }
            ?: return featuresForTier(LicenseTier.FREE)

        return parseLicenseJson(licenseFile.readText(Charsets.UTF_8))
    }

    fun parseLicenseJson(raw: String): LicenseFeatureSet {
        val revoked = BOOL_FIELD_REGEX("revoked").find(raw)?.groupValues?.get(1) == "true"
        if (revoked) {
            return featuresForTier(LicenseTier.FREE)
        }

        val expiresRaw = STRING_FIELD_REGEX("expires_at").find(raw)?.groupValues?.get(1)
        if (!expiresRaw.isNullOrBlank()) {
            try {
                if (Instant.parse(expiresRaw).isBefore(Instant.now())) {
                    return featuresForTier(LicenseTier.FREE)
                }
            } catch (_: Exception) {
                // Ignore unparseable timestamp
            }
        }

        val tierStr = STRING_FIELD_REGEX("tier").find(raw)?.groupValues?.get(1)
        val tier = LicenseTier.parse(tierStr)
        val tenantId = STRING_FIELD_REGEX("tenant_id").find(raw)?.groupValues?.get(1)
        val licenseId = STRING_FIELD_REGEX("license_id").find(raw)?.groupValues?.get(1)
        val ccUrl = STRING_FIELD_REGEX("control_center_url").find(raw)?.groupValues?.get(1)

        return featuresForTier(tier, tenantId, licenseId, ccUrl)
    }
}
