package com.zen.knockout.data.repository

import com.zen.knockout.data.model.Module
import com.zen.knockout.data.model.ModuleUpdateInfo

interface ModuleRepository {
    suspend fun getModules(): Result<List<Module>>
    suspend fun checkUpdate(module: Module): Result<ModuleUpdateInfo>
}
