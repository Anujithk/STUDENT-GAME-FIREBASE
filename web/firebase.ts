/**
 * Firebase Web SDK bridge contract (implemented in Phase 7).
 *
 * Keeps Firebase Authentication, Firestore persistence, and Cloud Functions
 * isolated from the Rust/WASM simulation loop.
 */

export interface FirebaseUserProfile {
    uid: string;
    username: string;
    email: string | null;
    level: number;
    experience: number;
    money: number;
}

export interface FirebasePlayerSave {
    position: [number, number, number];
    unlockedVehicles: string[];
    completedMissions: string[];
}

export interface FirebaseBridge {
    isConfigured(): boolean;
    getCurrentUserId(): string | null;
}

export const firebaseBridge: FirebaseBridge = {
    isConfigured(): boolean {
        return false;
    },
    getCurrentUserId(): string | null {
        return null;
    },
};
