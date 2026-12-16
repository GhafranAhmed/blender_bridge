#if UNITY_EDITOR
using System.IO;
using UnityEditor;
using UnityEditor.Animations;
using UnityEngine;

public class NeuroForgeWorldImporter : EditorWindow
{
    private string manifestPath = "Assets/NeuroForge/custom_castle_world_manifest.json";

    [MenuItem("Tools/NeuroForge3D/Import Living World")]
    public static void ShowWindow()
    {
        GetWindow<NeuroForgeWorldImporter>("NeuroForge3D Importer");
    }

    private void OnGUI()
    {
        GUILayout.Label("NeuroForge3D FBX + Manifest World Importer", EditorStyles.boldLabel);
        manifestPath = EditorGUILayout.TextField("Manifest JSON Path", manifestPath);

        if (GUILayout.Button("Assemble & Configure World"))
        {
            ImportWorld(manifestPath);
        }
    }

    public static void ImportWorld(string jsonPath)
    {
        if (!File.Exists(jsonPath))
        {
            Debug.LogError($"Manifest not found: {jsonPath}");
            return;
        }

        string dir = Path.GetDirectoryName(jsonPath);
        string baseName = Path.GetFileNameWithoutExtension(jsonPath).Replace("_manifest", "");
        string fbxAssetPath = Path.Combine(dir, $"{baseName}.fbx").Replace("\\", "/");
        string colAssetPath = Path.Combine(dir, $"{baseName}_colliders.fbx").Replace("\\", "/");

        GameObject worldPrefab = AssetDatabase.LoadAssetAtPath<GameObject>(fbxAssetPath);
        if (worldPrefab == null)
        {
            Debug.LogError($"FBX not found at {fbxAssetPath}. Copy .fbx and _colliders.fbx into Assets/NeuroForge/.");
            return;
        }

        GameObject worldInstance = (GameObject)PrefabUtility.InstantiatePrefab(worldPrefab);
        worldInstance.name = baseName;

        // Attach MeshColliders from _colliders.fbx
        GameObject colPrefab = AssetDatabase.LoadAssetAtPath<GameObject>(colAssetPath);
        if (colPrefab != null)
        {
            GameObject colRoot = new GameObject("PhysicsColliders");
            colRoot.transform.SetParent(worldInstance.transform, false);
            foreach (MeshFilter mf in colPrefab.GetComponentsInChildren<MeshFilter>())
            {
                GameObject colObj = new GameObject(mf.name);
                colObj.transform.SetParent(colRoot.transform, false);
                colObj.transform.localPosition = mf.transform.position;
                colObj.transform.localRotation = mf.transform.rotation;
                colObj.transform.localScale = mf.transform.lossyScale;
                MeshCollider mc = colObj.AddComponent<MeshCollider>();
                mc.sharedMesh = mf.sharedMesh;
                mc.convex = true;
            }
        }

        // Build AnimatorController from embedded FBX animation clips
        Object[] subAssets = AssetDatabase.LoadAllAssetsAtPath(fbxAssetPath);
        foreach (Animator anim in worldInstance.GetComponentsInChildren<Animator>())
        {
            string ctrlPath = $"{dir}/{anim.gameObject.name}_Controller.controller";
            AnimatorController ctrl = AnimatorController.CreateAnimatorControllerAtPath(ctrlPath);
            AnimatorStateMachine sm = ctrl.layers[0].stateMachine;

            foreach (Object sub in subAssets)
            {
                if (sub is AnimationClip clip && !clip.name.StartsWith("__preview__") && clip.name.Contains(anim.gameObject.name.Replace("_Rig", "")))
                {
                    AnimatorState st = sm.AddState(clip.name);
                    st.motion = clip;
                    if (clip.name.EndsWith("Idle"))
                    {
                        sm.defaultState = st;
                    }
                }
            }
            anim.runtimeAnimatorController = ctrl;
        }

        Selection.activeGameObject = worldInstance;
        Debug.Log($"NeuroForge3D: Assembled '{baseName}' with UCX colliders and Animator controllers!");
    }
}
#endif