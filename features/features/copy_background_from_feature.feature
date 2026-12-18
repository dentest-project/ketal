Feature: Copy the background of another feature
  People allowed to write in a project copy into the empty background of a draft feature the
  background of another feature of the same project.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And "Specs" contains the feature "Sign in"
    And "Sign in" has the scenario "Common"
    And the scenario "Common" of "Sign in" uses the step "I am signed in as {username}"
    And the scenario "Common" of "Sign in" is the background
    And "Specs" contains the feature "Sign out"
    And "Sign out" has the scenario "Leaving"
    And "Sign up" has the scenario "Prelude"
    And "Sign up" has the scenario "Signing up"
    And the scenario "Prelude" of "Sign up" is the background
    And Alice created the private project "Shuttle"
    And "root of Shuttle" contains the folder "Docs"
    And "Docs" contains the feature "Launch"
    And "Launch" has the scenario "Countdown"
    And the scenario "Countdown" of "Launch" is the background

  Scenario: Copying the background of another feature
    Given I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up |
      | background     | Prelude |
      | source feature | Sign in |
    Then the answer contains:
      | scenarios' type          | background, regular                         |
      | scenarios' steps         | Given I am signed in as {username}, nothing |
      | scenarios' steps' params | username, nothing                           |

  Scenario: Only a background receives a copy
    Given I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up    |
      | background     | Signing up |
      | source feature | Sign in    |
    Then it fails because the scenario is not a background

  Scenario: Only an empty background receives a copy
    Given the scenario "Prelude" of "Sign up" uses the step "I am signed in as {username}"
    And I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up |
      | background     | Prelude |
      | source feature | Sign in |
    Then it fails because the background is not empty

  Scenario: The other feature needs a background
    Given I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up  |
      | background     | Prelude  |
      | source feature | Sign out |
    Then it fails because the feature has no background

  Scenario: A feature cannot copy its own background
    Given I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up |
      | background     | Prelude |
      | source feature | Sign up |
    Then it fails because the feature cannot copy its own background

  Scenario: Backgrounds of another project cannot be copied
    Given I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up |
      | background     | Prelude |
      | source feature | Launch  |
    Then it fails because the feature does not exist

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up |
      | background     | Prelude |
      | source feature | Sign in |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to copy the background from feature with:
      | feature        | Sign up |
      | background     | Prelude |
      | source feature | Sign in |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to copy the background from feature with:
      | feature        | Sign up |
      | background     | Prelude |
      | source feature | Sign in |
    Then it fails because the project is archived
