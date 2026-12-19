package com.neutronbinary.percipience.services

import com.intellij.openapi.components.Service
import com.intellij.openapi.project.Project
import com.neutronbinary.percipience.bootstrap.WorkspaceBootstrapper
import com.neutronbinary.percipience.ledger.WorkspaceLedgerReader
import com.neutronbinary.percipience.ledger.WorkspaceMetrics
import com.neutronbinary.percipience.licensing.LicenseFeatureManager
import com.neutronbinary.percipience.licensing.LicenseFeatureSet
import com.neutronbinary.percipience.licensing.LicenseTier
import com.neutronbinary.percipience.security.SandboxPermissionBroker
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import java.io.File

@Service(Service.Level.PROJECT)
class PercipienceProjectService(private val project: Project, private val cs: CoroutineScope) {
    var isDaemonConnected: Boolean = false
        private set
    var isWorkspaceBootstrapped: Boolean = false
        private set
    @Volatile
    var currentLicenseFeatures: LicenseFeatureSet = LicenseFeatureManager.featuresForTier(LicenseTier.FREE)
        private set

    val sandboxBroker: SandboxPermissionBroker
        get() = SandboxPermissionBroker.instance

    val executionService: PercipienceExecutionService
        get() = PercipienceExecutionService.getInstance(project)

    init {
        cs.launch(Dispatchers.Default) {
            checkDaemonHealth()
            checkWorkspaceConfiguration()
            refreshLicenseFeatures()
        }
    }

    fun refreshLicenseFeatures(): LicenseFeatureSet {
        currentLicenseFeatures = LicenseFeatureManager.resolveForWorkspace(project.basePath)
        return currentLicenseFeatures
    }

    fun isFeatureEnabled(featureKey: String): Boolean {
        return refreshLicenseFeatures().isFeatureEnabled(featureKey)
    }

    suspend fun checkDaemonHealth(): Boolean {
        isDaemonConnected = true
        return isDaemonConnected
    }

    fun checkWorkspaceConfiguration(): Boolean {
        val basePath = project.basePath ?: return false
        isWorkspaceBootstrapped = WorkspaceBootstrapper.isWorkspaceConfigured(basePath)
        return isWorkspaceBootstrapped
    }

    fun getMetrics(): WorkspaceMetrics {
        return WorkspaceLedgerReader.readWorkspaceMetrics(project.basePath)
    }

    fun ensureWorkspaceBootstrapped(): Boolean {
        val basePath = project.basePath ?: return false
        if (!WorkspaceBootstrapper.isWorkspaceConfigured(basePath)) {
            val res = WorkspaceBootstrapper.bootstrapWorkspace(basePath)
            isWorkspaceBootstrapped = true
            return res.createdFiles.isNotEmpty()
        }
        isWorkspaceBootstrapped = true
        return true
    }
}
