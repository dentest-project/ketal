Feature: Duplicate a scenario
  People allowed to write in a project duplicate the scenarios of its draft features, with their
  steps. The copy comes last.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the folder "Specs"
    And "Specs" contains the feature "Sign up"
    And "Sign up" has the scenario "Signing up"
    And "Sign up" has the scenario "Signing in"

  Scenario: Duplicating a scenario
    Given the project "Rocket" has the given step "I am signed in as {username}"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"
    And I am signed in as Alice
    When I want to duplicate the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then the answer contains:
      | scenarios                | Signing up, Signing in, Signing up (copy)                                       |
      | scenarios' steps         | Given I am signed in as {username}, nothing, Given I am signed in as {username} |
      | scenarios' steps' params | username, nothing, username                                                     |

  Scenario: The background cannot be duplicated
    Given the scenario "Signing up" of "Sign up" is the background
    And I am signed in as Alice
    When I want to duplicate the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the background cannot be duplicated

  Scenario: Only draft features can be changed
    Given the feature "Sign up" is ready to dev
    And I am signed in as Alice
    When I want to duplicate the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the feature is not a draft

  Scenario: Members who may only read cannot change features
    Given I am signed in as Bob
    When I want to duplicate the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because I am not allowed to write in the project

  Scenario: Archived projects cannot be changed
    Given the project "Rocket" is archived
    And I am signed in as Alice
    When I want to duplicate the scenario with:
      | feature  | Sign up    |
      | scenario | Signing up |
    Then it fails because the project is archived
