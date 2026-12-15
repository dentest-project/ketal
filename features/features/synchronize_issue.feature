Feature: Synchronize an issue
  People allowed to write in a project send its features to the issues they are linked to, in the
  issue tracker of the organization. Projects outside organizations have nothing to send them to.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And the organization "Acme" uses these issue trackers:
      | issue tracker | api url                         | user identifier | access token |
      | jira          | https://acme.atlassian.net      | bot@acme.test   | secret       |
    And Alice created the private project "Rocket" in the organization "Acme"
    And Alice created the private project "Garage"
    And Bob is a member of the project "Rocket" with the permission read
    And "root of Rocket" contains the feature "Sign up"
    And "root of Garage" contains the feature "Park"
    And "Sign up" has the scenario "Signing up"
    And the project "Rocket" has the given step "I am signed in as {username}"
    And the scenario "Signing up" of "Sign up" uses the step "I am signed in as {username}"

  Scenario: Sending a feature to its issue
    Given I am signed in as Alice
    When I want to fill the inline parameter with:
      | feature       | Sign up                            |
      | scenario step | Given I am signed in as {username} |
      | step part     | username                           |
      | content       | alice                              |
    And I want to describe the feature with:
      | feature     | Sign up                            |
      | description | Visitors create their own account |
    And I want to link an issue with:
      | feature       | Sign up                                 |
      | issue tracker | jira                                    |
      | link          | https://acme.atlassian.net/browse/RKT-1 |
    And I want to synchronize the issue with:
      | feature | Sign up                                 |
      | issue   | https://acme.atlassian.net/browse/RKT-1 |
    Then it succeeds
    And the issue "https://acme.atlassian.net/browse/RKT-1" has been sent:
      ```
      {panel:bgColor=#e3fcef}
      *Visitors create their own account*
      {panel}
      {panel:bgColor=#deebff}
      *Scenario: Signing up*


      *Given* I am signed in as _alice_
      {panel}
      ```

  Scenario: Projects outside organizations have no issue tracker
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Park                                    |
      | issue tracker | jira                                    |
      | link          | https://acme.atlassian.net/browse/GAR-1 |
    And I want to synchronize the issue with:
      | feature | Park                                    |
      | issue   | https://acme.atlassian.net/browse/GAR-1 |
    Then it succeeds
    And nothing has been sent to the issue "https://acme.atlassian.net/browse/GAR-1"

  Scenario: The organization does not use the issue tracker
    Given Alice created the organization "Globex"
    And Alice created the private project "Shuttle" in the organization "Globex"
    And "root of Shuttle" contains the feature "Launch"
    And I am signed in as Alice
    When I want to link an issue with:
      | feature       | Launch                                  |
      | issue tracker | jira                                    |
      | link          | https://acme.atlassian.net/browse/SHU-1 |
    And I want to synchronize the issue with:
      | feature | Launch                                  |
      | issue   | https://acme.atlassian.net/browse/SHU-1 |
    Then it fails because the issue tracker configuration does not exist

  Scenario: The issue is not linked to the feature
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up                                 |
      | issue tracker | jira                                    |
      | link          | https://acme.atlassian.net/browse/RKT-1 |
    And I want to unlink the issue with:
      | feature | Sign up                                 |
      | issue   | https://acme.atlassian.net/browse/RKT-1 |
    And I want to synchronize the issue with:
      | feature | Sign up                                 |
      | issue   | https://acme.atlassian.net/browse/RKT-1 |
    Then it fails because the issue does not exist

  Scenario: Members who may only read cannot synchronize issues
    Given I am signed in as Alice
    When I want to link an issue with:
      | feature       | Sign up                                 |
      | issue tracker | jira                                    |
      | link          | https://acme.atlassian.net/browse/RKT-1 |
    And Bob wants to synchronize the issue with:
      | feature | Sign up                                 |
      | issue   | https://acme.atlassian.net/browse/RKT-1 |
    Then it fails because I am not allowed to write in the project
