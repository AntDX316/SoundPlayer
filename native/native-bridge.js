const invokeNative = window.__TAURI__.core.invoke;
window.electronAPI = {
    showOpenDialog: () => invokeNative('choose_library', { save: false }),
    showSaveDialog: () => invokeNative('choose_library', { save: true }),
    loadFile: path => invokeNative('load_library', { path }),
    saveFile: (path, bytes) => invokeNative('save_library', bytes, {
        headers: { 'x-library-path': encodeURIComponent(path) }
    })
};

window.saveBeforeClose = async () => {
    try {
        const player = window.soundPlayer;
        if (player?.db && !player.libraryBusy) await player.saveState();
    } finally {
        await invokeNative('finish_close');
    }
};
