#define EXCODES_CORE_BUILD
#include "excodes/core.h"
#include <stdlib.h>
#include <string.h>
#if defined(_WIN32)
 #define WIN32_LEAN_AND_MEAN
 #include <windows.h>
 typedef HMODULE excodes_library;
 static excodes_library library_open(const char *p){return LoadLibraryA(p);}
 static void *library_symbol(excodes_library l,const char *n){return (void *)GetProcAddress(l,n);}
 static void library_close(excodes_library l){if(l)FreeLibrary(l);}
#elif defined(__APPLE__) || defined(__linux__)
 #include <dlfcn.h>
 typedef void *excodes_library;
 static excodes_library library_open(const char *p){return dlopen(p,RTLD_NOW|RTLD_LOCAL);}
 static void *library_symbol(excodes_library l,const char *n){return dlsym(l,n);}
 static void library_close(excodes_library l){if(l)dlclose(l);}
#else
 #error "ExCodes Core supports Windows, macOS and Linux."
#endif
#define EXCODES_MAX_MODULES 64u
typedef struct module_entry {excodes_library library;const excodes_module_info *info;excodes_module_shutdown_fn shutdown;} module_entry;
struct excodes_core {module_entry modules[EXCODES_MAX_MODULES];size_t count;};
excodes_core *excodes_core_create(void){return (excodes_core *)calloc(1u,sizeof(excodes_core));}
void excodes_core_destroy(excodes_core *core){
 if(!core)return;
 while(core->count){module_entry *e=&core->modules[--core->count];if(e->shutdown)e->shutdown();library_close(e->library);memset(e,0,sizeof(*e));}
 free(core);
}
excodes_status excodes_core_load_module(excodes_core *core,const char *path){
 if(!core||!path||!path[0])return EXCODES_INVALID_ARGUMENT;
 if(core->count>=EXCODES_MAX_MODULES)return EXCODES_OUT_OF_MEMORY;
 excodes_library lib=library_open(path);if(!lib)return EXCODES_LOAD_FAILED;
 excodes_module_query_fn query=(excodes_module_query_fn)library_symbol(lib,"excodes_module_query");
 excodes_module_shutdown_fn shutdown=(excodes_module_shutdown_fn)library_symbol(lib,"excodes_module_shutdown");
 if(!query){library_close(lib);return EXCODES_LOAD_FAILED;}
 const excodes_module_info *info=query();
 if(!info||!info->name||info->abi_version!=EXCODES_CORE_ABI){library_close(lib);return EXCODES_ABI_MISMATCH;}
 for(size_t i=0;i<core->count;i++)if(strcmp(core->modules[i].info->name,info->name)==0){library_close(lib);return EXCODES_ALREADY_LOADED;}
 module_entry *e=&core->modules[core->count++];e->library=lib;e->info=info;e->shutdown=shutdown;return EXCODES_OK;
}
excodes_status excodes_core_unload_module(excodes_core *core,const char *name){
 if(!core||!name||!name[0])return EXCODES_INVALID_ARGUMENT;
 for(size_t i=0;i<core->count;i++){module_entry *e=&core->modules[i];if(strcmp(e->info->name,name)==0){
  if(e->shutdown)e->shutdown();library_close(e->library);
  if(i+1<core->count)memmove(&core->modules[i],&core->modules[i+1],(core->count-i-1)*sizeof(module_entry));
  memset(&core->modules[--core->count],0,sizeof(module_entry));return EXCODES_OK;
 }}
 return EXCODES_NOT_FOUND;
}
size_t excodes_core_module_count(const excodes_core *core){return core?core->count:0u;}
const excodes_module_info *excodes_core_module_at(const excodes_core *core,size_t i){return core&&i<core->count?core->modules[i].info:NULL;}
const char *excodes_status_string(excodes_status s){
 switch(s){case EXCODES_OK:return "ok";case EXCODES_INVALID_ARGUMENT:return "invalid argument";case EXCODES_NOT_FOUND:return "not found";case EXCODES_ALREADY_LOADED:return "module already loaded";case EXCODES_LOAD_FAILED:return "module load failed";case EXCODES_ABI_MISMATCH:return "module ABI mismatch";case EXCODES_OUT_OF_MEMORY:return "module capacity exhausted";default:return "internal error";}
}
