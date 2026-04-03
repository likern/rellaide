do {
  let root = (jj root | str trim)
  let repo = ($root | path basename)
  let out_dir = ($root | path dirname)
  let ts = (date now | format date '%Y-%m-%d-%H%M%S')
  let temp_dir = (mktemp -t --dry $"($repo)-src-XXXXXX-($ts).tar.gz")

  let excludes = [
    '--exclude=.jj'
    '--exclude=.git'
    '--exclude=.zed'
    '--exclude=node_modules'
    '--exclude=*/node_modules'
    '--exclude=target'
    '--exclude=*/target'
    '--exclude=dist'
    '--exclude=*/dist'
    '--exclude=playwright-report'
    '--exclude=*/playwright-report'
    '--exclude=test-results'
    '--exclude=*/test-results'
    '--exclude=blob-report'
    '--exclude=*/blob-report'
  ]

  ^tar -czf $temp_dir -C $root ...$excludes .
  print $temp_dir
}
